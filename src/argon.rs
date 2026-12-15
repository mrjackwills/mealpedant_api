use argon2::{
    Algorithm::Argon2id, Argon2, Params, ParamsBuilder, PasswordHash, PasswordHasher,
    PasswordVerifier, Version::V0x13,
};
use std::{fmt, sync::LazyLock};

use crate::{C, S, api_error::ApiError};

#[expect(clippy::unwrap_used)]
#[cfg(debug_assertions)]
static PARAMS: LazyLock<Params> = LazyLock::new(|| {
    ParamsBuilder::new()
        .m_cost(4096)
        .t_cost(1)
        .p_cost(1)
        .build()
        .unwrap()
});

#[cfg(not(debug_assertions))]
#[expect(clippy::unwrap_used)]
static PARAMS: LazyLock<Params> = LazyLock::new(|| {
    ParamsBuilder::new()
        .m_cost(19_456)
        .t_cost(4)
        .p_cost(1)
        .build()
        .unwrap()
});

fn get_hasher() -> Argon2<'static> {
    Argon2::new(Argon2id, V0x13, C!(PARAMS))
}

// Need to look into this
#[derive(Clone, PartialEq, Eq)]
pub struct ArgonHash(pub String);

impl fmt::Display for ArgonHash {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl ArgonHash {
    // Could to impl<AsRef String> here?
    pub async fn new(password: String) -> Result<Self, ApiError> {
        let password_hash = Self::hash_password(password).await?;
        Ok(Self(password_hash))
    }

    //  Argon2::new(Argon2id, V0x13, PARAMS.clone())

    /// create a password hash, use blocking to run in own thread
    async fn hash_password(password: String) -> Result<String, ApiError> {
        tokio::task::spawn_blocking(move || -> Result<String, ApiError> {
            let config = get_hasher();
            match config.hash_password(password.as_bytes()) {
                Ok(h) => Ok(h.to_string()),
                Err(e) => {
                    tracing::error!("{e}");
                    Err(ApiError::Internal(S!("password_hash generate")))
                }
            }
        })
        .await
        .map_err(|_| ApiError::Internal(S!("hash_password join error")))?
    }
}

/// check a password against a known password hash, use blocking to run in own thread
pub async fn verify_password(password: &str, argon_hash: ArgonHash) -> Result<bool, ApiError> {
    let password = S!(password);
    tokio::task::spawn_blocking(move || -> Result<bool, ApiError> {
        PasswordHash::new(&argon_hash.0).map_or_else(
            |_| Err(ApiError::Internal(S!("verify_password::new_hash"))),
            |hash| {
                Ok(get_hasher()
                    .verify_password(password.as_bytes(), &hash)
                    .is_ok())
            },
        )
    })
    .await
    .map_err(|_| ApiError::Internal(S!("verify_password join error")))?
}
/// http tests - ran via actual requests to a (local) server
/// cargo watch -q -c -w src/ -x 'test argon_mod -- --test-threads=1 --nocapture'
#[cfg(test)]
#[expect(clippy::pedantic, clippy::unwrap_used)]
mod tests {

    use rand::RngExt;
    use regex::Regex;
    use std::sync::LazyLock;

    use crate::S;

    use super::*;

    static ARGON_REGEX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\$argon2id\$v=19\$m=4096,t=1,p=1\$[a-zA-Z0-9+/=]{22}\$[a-zA-Z0-9+/=]{43}")
            .unwrap()
    });

    fn ran_s(x: usize) -> String {
        rand::rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(x)
            .map(char::from)
            .collect()
    }

    #[tokio::test]
    async fn argon_mod_hash() {
        let password = ran_s(20);
        let result = ArgonHash::new(C!(password)).await;
        assert!(result.is_ok());
        assert!(ARGON_REGEX.is_match(&result.unwrap().to_string()));
    }

    #[tokio::test]
    async fn argon_mod_verify_random() {
        let password = ran_s(20);
        let argon_hash = ArgonHash::new(C!(password)).await.unwrap();

        // Verify true
        let result = verify_password(&password, argon_hash).await;
        assert!(result.is_ok());
        assert!(result.unwrap());

        // Verify false
        let short_pass = password.chars().take(19).collect::<String>();
        let argon_hash = ArgonHash::new(C!(password)).await.unwrap();
        let result = verify_password(&short_pass, argon_hash).await;
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[tokio::test]
    async fn argon_mod_verify_known() {
        let password = "This is a known password";
        let password_hash = ArgonHash(S!(
            "$argon2id$v=19$m=4096,t=5,p=1$rahU5enqn3WcOo9A58Ifjw$I+7yA6+29LuB5jzPUwnxtLoH66Lng7ExWqHdivwj8Es"
        ));

        // Verify true
        let result = verify_password(password, C!(password_hash)).await;
        assert!(result.is_ok());
        assert!(result.unwrap());

        // Verify false
        let result = verify_password("this is a known password", password_hash).await;
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }
}
