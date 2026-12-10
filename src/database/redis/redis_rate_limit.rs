use fred::types::scan::Scanner;
use fred::{clients::Pool, interfaces::KeysInterface};
use futures::stream::TryStreamExt;
use std::net::IpAddr;
use ulid::Ulid;

use super::{ONE_MINUTE_AS_SEC, RedisKey, RedisSession};
use crate::api_error::ApiError;
use crate::servers::{ij::LimitKey, oj::Limit};

pub struct RateLimit;

impl RateLimit {
    fn key_ip(ip: IpAddr) -> String {
        RedisKey::RateLimitIp(ip).to_string()
    }

    fn key_email(email: String) -> String {
        RedisKey::RateLimitEmail(email).to_string()
    }

    /// Keep the value after the second separator, including any later `::`
    fn key_value(key: &str) -> String {
        key.splitn(3, "::").nth(2).unwrap_or_default().to_owned()
    }

    /// Check an incoming request to see if it is ratelimited or not
    pub async fn check(redis: &Pool, ip: IpAddr, ulid: Option<Ulid>) -> Result<(), ApiError> {
        let (limits, key) = if let Some(ulid) = ulid
            && let Some(session) = RedisSession::exists(redis, &ulid).await?
        {
            ((1000, 500), Self::key_email(session.email))
        } else {
            ((400, 200), Self::key_ip(ip))
        };

        let count = redis.incr::<usize, _>(&key).await?;

        if count == 1 {
            redis.expire::<(), _>(&key, ONE_MINUTE_AS_SEC, None).await?;
            return Ok(());
        }
        if count == limits.1 + 1 {
            redis.expire::<(), _>(&key, ONE_MINUTE_AS_SEC, None).await?;
            return Err(ApiError::RateLimited(ONE_MINUTE_AS_SEC));
        }
        if count > limits.1 + 1 {
            if count > limits.0 {
                redis
                    .expire::<(), _>(&key, ONE_MINUTE_AS_SEC * 5, None)
                    .await?;
            }
            return Err(ApiError::RateLimited(redis.ttl::<i64, &str>(&key).await?));
        }

        Ok(())
    }

    /// Get all current rate limits - is either based on user_email or ip address
    /// Used by admin, keys("*") is not a great function to call
    pub async fn get_all(redis: &Pool) -> Result<Vec<Limit>, ApiError> {
        let mut output = vec![];
        let mut scanner = redis.next().scan("ratelimit::*", Some(100), None);
        while let Some(mut page) = scanner.try_next().await? {
            if let Some(page) = page.take_results() {
                for i in page {
                    let key = i.as_str().unwrap_or_default().to_owned();
                    let points = redis.get(&key).await?;
                    let key = Self::key_value(&key);
                    output.push(Limit { key, points });
                }
            }
            page.next();
        }
        Ok(output)
    }

    /// Get all current rate limits - is either based on user_email or ip address
    pub async fn delete(limit_key: LimitKey, redis: &Pool) -> Result<(), ApiError> {
        let key = match limit_key {
            LimitKey::Email(e) => Self::key_email(e),
            LimitKey::Ip(i) => Self::key_ip(i),
        };

        redis.del::<(), _>(key.clone()).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::RateLimit;

    #[test]
    fn key_value_keeps_the_full_value() {
        assert_eq!(
            RateLimit::key_value("ratelimit::ip::127.0.0.1"),
            "127.0.0.1"
        );
        assert_eq!(
            RateLimit::key_value("ratelimit::ip::2001:db8::1"),
            "2001:db8::1"
        );
        assert_eq!(RateLimit::key_value("ratelimit::email::a@b.com"), "a@b.com");
        assert_eq!(RateLimit::key_value(""), "");
    }
}
