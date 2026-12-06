use sqlx::{PgPool, types::time::OffsetDateTime};

use crate::{api_error::ApiError, argon::ArgonHash};

use super::ModelUserAgentIp;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPasswordReset {
    pub registered_user_id: i64,
    pub email: String,
    pub full_name: String,
    pub password_reset_id: i64,
    pub reset_string: String,
    pub timestamp: OffsetDateTime,
    pub two_fa_backup_count: Option<i64>,
    pub two_fa_secret: Option<String>,
}

impl ModelPasswordReset {
    /// Consume any older resets, and insert a new password reset entry
    pub async fn insert(
        db: &PgPool,
        registered_user_id: i64,
        secret: &str,
        req: ModelUserAgentIp,
    ) -> Result<(), ApiError> {
        let mut transaction = db.begin().await?;

        sqlx::query!(
            "UPDATE password_reset SET consumed = 'true' WHERE registered_user_id = $1 AND consumed IS NOT TRUE",
            registered_user_id
        )
        .execute(&mut *transaction)
        .await?;

        sqlx::query!(
            "
INSERT INTO 
    password_reset (
        registered_user_id,
        reset_string,
        ip_id,
        user_agent_id
    )
VALUES
    ($1, $2, $3, $4)",
            registered_user_id,
            secret,
            req.ip_id,
            req.user_agent_id
        )
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;
        Ok(())
    }

    /// Set the new password, and consume the reset, in one transaction
    pub async fn consume_and_set_password(
        db: &PgPool,
        password_reset_id: i64,
        registered_user_id: i64,
        password_hash: &ArgonHash,
    ) -> Result<(), ApiError> {
        let mut transaction = db.begin().await?;

        sqlx::query!(
            "UPDATE registered_user SET password_hash = $1 WHERE registered_user_id = $2",
            password_hash.to_string(),
            registered_user_id
        )
        .execute(&mut *transaction)
        .await?;

        sqlx::query!(
            "UPDATE password_reset SET consumed = 'true' WHERE password_reset_id = $1",
            password_reset_id
        )
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;
        Ok(())
    }

    /// Find a valid password reset by email, for when user is submitting their address to create a new one
    pub async fn get_by_email(db: &PgPool, email: &str) -> Result<Option<Self>, ApiError> {
        Ok(sqlx::query_as!(
            Self,
            r"
        SELECT
            ru.registered_user_id,
            ru.email,
            ru.full_name,
            pr.timestamp,
            pr.password_reset_id,
            pr.reset_string,
            tfs.two_fa_secret,
            (
                SELECT
                    COALESCE(COUNT(*), 0)
                FROM
                    two_fa_backup
                WHERE
                    registered_user_id = ru.registered_user_id
            ) AS two_fa_backup_count
        FROM
            password_reset pr
            LEFT JOIN registered_user ru USING(registered_user_id)
            LEFT JOIN two_fa_secret tfs USING(registered_user_id)
        WHERE
            ru.email = $1
            AND pr.timestamp >= NOW () - INTERVAL '1 hour'
            AND pr.consumed IS NOT TRUE
        ORDER BY
            pr.timestamp DESC
        LIMIT 1",
            email.to_lowercase()
        )
        .fetch_optional(db)
        .await?)
    }

    /// Find a valid password reset by secret, for when user is attempting to follow the secret sent via email
    pub async fn get_by_secret(db: &PgPool, secret: &str) -> Result<Option<Self>, ApiError> {
        Ok(sqlx::query_as!(
            Self,
            r#"
SELECT
    ru.registered_user_id AS "registered_user_id!",
    ru.email AS "email!",
    ru.full_name AS "full_name!",
    pr.timestamp AS "timestamp!",
    pr.password_reset_id AS "password_reset_id!",
    pr.reset_string AS "reset_string!",
    tfs.two_fa_secret,
    (
        SELECT
            COALESCE(COUNT(*), 0)
        FROM
            two_fa_backup
        WHERE
            registered_user_id = ru.registered_user_id
    ) AS "two_fa_backup_count!"
FROM
    password_reset pr
LEFT JOIN
    registered_user ru USING(registered_user_id)
LEFT JOIN
    two_fa_secret tfs USING(registered_user_id)
WHERE
    pr.reset_string = $1
    AND pr.timestamp >= NOW () - INTERVAL '1 hour'
    AND pr.consumed IS NOT TRUE"#,
            secret
        )
        .fetch_optional(db)
        .await?)
    }
}
