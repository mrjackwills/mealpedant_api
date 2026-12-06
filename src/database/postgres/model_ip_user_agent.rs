use fred::{clients::Pool, interfaces::KeysInterface, types::Expiration};
use std::net::IpAddr;

use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction, types::ipnetwork::IpNetwork};

use crate::{
    C,
    api_error::ApiError,
    database::redis::{ONE_DAY_AS_SEC, RedisKey},
    servers::{ApiState, ReqIP, get_user_agent_header},
};

#[derive(Debug, Clone)]
pub struct ReqUserAgentIp {
    pub user_agent: String,
    pub ip: IpAddr,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Ip {
    ip_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Useragent {
    user_agent_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelUserAgentIp {
    pub user_agent_id: i64,
    pub user_agent: String,
    pub ip_id: i64,
    pub ip: IpAddr,
}

impl ModelUserAgentIp {
    fn key_ip(ip: IpAddr) -> String {
        RedisKey::CacheIp(ip).to_string()
    }

    fn key_useragent(useragent: &str) -> String {
        RedisKey::CacheUseragent(useragent).to_string()
    }

    /// Cache both ids, with the same expiry, so that the cache cannot grow without limit
    async fn insert_cache(&self, redis: &Pool) -> Result<(), ApiError> {
        let expire = || Some(Expiration::EX(ONE_DAY_AS_SEC));
        redis
            .set::<(), _, _>(
                Self::key_ip(self.ip),
                self.ip_id,
                expire(),
                None,
                false,
            )
            .await?;
        Ok(redis
            .set(
                Self::key_useragent(&self.user_agent),
                self.user_agent_id,
                expire(),
                None,
                false,
            )
            .await?)
    }

    async fn get_cache(
        redis: &Pool,
        ip: IpAddr,
        user_agent: &str,
    ) -> Result<Option<Self>, ApiError> {
        Ok(
            if let Some(ip_id) = redis.get(Self::key_ip(ip)).await?
                && let Some(user_agent_id) = redis.get(Self::key_useragent(user_agent)).await?
            {
                Some(Self {
                    ip,
                    user_agent: user_agent.to_owned(),
                    ip_id,
                    user_agent_id,
                })
            } else {
                None
            },
        )
    }

    /// Have to cast as inet in the query, until sqlx gets updated
    /// get ip_id
    async fn get_ip(
        transaction: &mut Transaction<'_, Postgres>,
        req: &ReqUserAgentIp,
    ) -> Result<Option<Ip>, sqlx::Error> {
        sqlx::query_as!(
            Ip,
            "SELECT ip_id from ip_address WHERE ip = $1",
            IpNetwork::from(req.ip)
        )
        .fetch_optional(&mut **transaction)
        .await
    }

    /// Have to cast as inet in the query, until sqlx gets updated
    /// Insert ip into postgres
    async fn insert_ip(
        transaction: &mut Transaction<'_, Postgres>,
        req: &ReqUserAgentIp,
    ) -> Result<Ip, sqlx::Error> {
        sqlx::query_as!(
            Ip,
            "INSERT INTO ip_address(ip) VALUES ($1) RETURNING ip_id",
            IpNetwork::from(req.ip)
        )
        .fetch_one(&mut **transaction)
        .await
    }

    /// get user_agent_id
    async fn get_user_agent(
        transaction: &mut Transaction<'_, Postgres>,
        req: &ReqUserAgentIp,
    ) -> Result<Option<Useragent>, sqlx::Error> {
        sqlx::query_as!(
            Useragent,
            "SELECT user_agent_id from user_agent WHERE user_agent_string = $1",
            &req.user_agent
        )
        .fetch_optional(&mut **transaction)
        .await
    }

    /// Insert useragent into postgres
    async fn insert_user_agent(
        transaction: &mut Transaction<'_, Postgres>,
        req: &ReqUserAgentIp,
    ) -> Result<Useragent, sqlx::Error> {
        sqlx::query_as!(
            Useragent,
            "INSERT INTO user_agent(user_agent_string) VALUES ($1) RETURNING user_agent_id",
            &req.user_agent
        )
        .fetch_one(&mut **transaction)
        .await
    }

    /// get ip_id and user_agent_id
    pub async fn get(
        postgres: &PgPool,
        redis: &Pool,
        req: &ReqUserAgentIp,
    ) -> Result<Self, ApiError> {
        if let Some(cache) = Self::get_cache(redis, req.ip, &req.user_agent).await? {
            return Ok(cache);
        }

        let mut transaction = postgres.begin().await?;
        let ip_id = match Self::get_ip(&mut transaction, req).await? {
            Some(ip) => ip,
            _ => Self::insert_ip(&mut transaction, req).await?,
        };
        let user_agent_id = match Self::get_user_agent(&mut transaction, req).await? {
            Some(user_agent) => user_agent,
            _ => Self::insert_user_agent(&mut transaction, req).await?,
        };
        transaction.commit().await?;

        let output = Self {
            user_agent: C!(req.user_agent),
            ip: req.ip,
            user_agent_id: user_agent_id.user_agent_id,
            ip_id: ip_id.ip_id,
        };

        output.insert_cache(redis).await?;

        Ok(output)
    }
}

// Hmm. fic this!
/// Get, or insert, ip_address & user agent into db, and inject into handler, if so required
impl<S> FromRequestParts<S> for ModelUserAgentIp
where
    ApiState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let state = ApiState::from_ref(state);

        let useragent_ip = ReqUserAgentIp {
            user_agent: get_user_agent_header(&parts.headers),
            ip: ReqIP::try_from(parts)?.get(),
        };
        Self::get(&state.postgres, &state.redis, &useragent_ip).await
    }
}

/// cargo watch -q -c -w src/ -x 'test db_postgres_model_ip_useragent -- --test-threads=1 --nocapture'
#[cfg(test)]
#[expect(clippy::pedantic, clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{
        S,
        servers::api_tests::{TestSetup, get_keys, setup},
    };

    #[tokio::test]
    /// Returns None
    async fn db_postgres_model_ip_useragent_get_ip_transaction() {
        let test_setup = setup().await;
        let mut transaction = test_setup.postgres.begin().await.unwrap();
        let req = TestSetup::gen_req();

        let result = ModelUserAgentIp::get_ip(&mut transaction, &req).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
        transaction.rollback().await.unwrap();
    }

    #[tokio::test]
    /// Insert returns Ok(), and ip_id > 0
    async fn db_postgres_model_ip_useragent_insert_ip_transaction() {
        let test_setup = setup().await;
        let mut transaction = test_setup.postgres.begin().await.unwrap();
        let req = TestSetup::gen_req();

        let result = ModelUserAgentIp::insert_ip(&mut transaction, &req).await;
        assert!(result.is_ok());
        assert!(result.unwrap().ip_id > 0);
        transaction.rollback().await.unwrap();
    }

    #[tokio::test]
    /// Insert ok, and get ok
    async fn db_postgres_model_ip_useragent_insert_get_ip_transaction() {
        let test_setup = setup().await;
        let mut transaction = test_setup.postgres.begin().await.unwrap();
        let req = TestSetup::gen_req();
        let result = ModelUserAgentIp::insert_ip(&mut transaction, &req).await;
        assert!(result.is_ok());

        let result = ModelUserAgentIp::get_ip(&mut transaction, &req).await;
        assert!(result.is_ok());
        assert!(result.as_ref().unwrap().is_some());
        assert!(result.unwrap().unwrap().ip_id > 0);

        transaction.rollback().await.unwrap();
    }

    #[tokio::test]
    /// Returns None
    async fn db_postgres_model_ip_useragent_get_user_agent_transaction() {
        let test_setup = setup().await;
        let mut transaction = test_setup.postgres.begin().await.unwrap();
        let req = TestSetup::gen_req();

        let result = ModelUserAgentIp::get_user_agent(&mut transaction, &req).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
        transaction.rollback().await.unwrap();
    }

    #[tokio::test]
    /// Insert returns Ok(), and user_agent_id > 0
    async fn db_postgres_model_ip_useragent_insert_user_agent_transaction() {
        let test_setup = setup().await;
        let mut transaction = test_setup.postgres.begin().await.unwrap();
        let req = TestSetup::gen_req();

        let result = ModelUserAgentIp::insert_user_agent(&mut transaction, &req).await;
        assert!(result.is_ok());
        assert!(result.unwrap().user_agent_id > 0);
        transaction.rollback().await.unwrap();
    }

    #[tokio::test]
    /// Insert ok, and get ok
    async fn db_postgres_model_ip_useragent_insert_get_user_agent_transaction() {
        let test_setup = setup().await;
        let mut transaction = test_setup.postgres.begin().await.unwrap();
        let req = TestSetup::gen_req();

        let result = ModelUserAgentIp::insert_user_agent(&mut transaction, &req).await;
        assert!(result.is_ok());

        let result = ModelUserAgentIp::get_user_agent(&mut transaction, &req).await;
        assert!(result.is_ok());
        assert!(result.as_ref().unwrap().is_some());
        assert!(result.unwrap().unwrap().user_agent_id > 0);

        transaction.rollback().await.unwrap();
    }

    #[tokio::test]
    /// Full test of get, will insert new ip & user agents
    async fn db_postgres_model_ip_useragent_get() {
        let test_setup = setup().await;
        let req = TestSetup::gen_req();

        let result = ModelUserAgentIp::get(&test_setup.postgres, &test_setup.redis, &req).await;
        assert!(result.is_ok());

        let result = result.unwrap();
        assert!(result.ip_id > 0);
        assert!(result.user_agent_id > 0);
        assert_eq!(result.ip, req.ip);
        assert_eq!(result.user_agent, req.user_agent);

        let cache = get_keys(&test_setup.redis, "*").await;

        // Contains cache
        assert!(cache.contains(&S!("cache::useragent::test_user_agent")));
        assert!(cache.contains(&S!("cache::ip::123.123.123.123")));

        let cache: Option<i64> = test_setup
            .redis
            .get("cache::useragent::test_user_agent")
            .await
            .unwrap();
        assert!(cache.is_some());

        let cache: Option<i64> = test_setup
            .redis
            .get("cache::ip::123.123.123.123")
            .await
            .unwrap();
        assert!(cache.is_some());
    }

    #[tokio::test]
    /// Both cache keys have the same ttl
    async fn db_postgres_model_ip_useragent_cache_ttl() {
        let test_setup = setup().await;
        let req = TestSetup::gen_req();

        let result = ModelUserAgentIp::get(&test_setup.postgres, &test_setup.redis, &req).await;
        assert!(result.is_ok());

        let ip_ttl: i64 = test_setup
            .redis
            .ttl(ModelUserAgentIp::key_ip(req.ip))
            .await
            .unwrap();
        let user_agent_ttl: i64 = test_setup
            .redis
            .ttl(ModelUserAgentIp::key_useragent(&req.user_agent))
            .await
            .unwrap();

        assert!(ip_ttl > 0);
        assert_eq!(ip_ttl, user_agent_ttl);
        assert!(ip_ttl <= ONE_DAY_AS_SEC);
    }
}
