use crate::{
    C, S,
    api_error::ApiError,
    helpers::{gen_random_hex, now_utc},
    parse_env::AppEnv,
    servers::api::get_log_names,
};
use std::{fmt, io::ErrorKind, path::PathBuf, process::ExitStatus};
use tokio::io::AsyncWriteExt;
use tracing::error;

#[derive(Debug, Clone)]
pub struct BackupEnv {
    pub location_backup: String,
    pub location_logs: String,
    backup_age: String,
    location_redis: String,
    location_public: String,
    location_photo_original: String,
    location_photo_converted: String,
    location_temp: String,
    pg_database: String,
    pg_host: String,
    pg_password: String,
    pg_port: u16,
    pg_user: String,
}

impl BackupEnv {
    pub fn new(app_env: &AppEnv) -> Self {
        Self {
            backup_age: C!(app_env.backup_age),
            location_backup: C!(app_env.location.backup),
            location_logs: C!(app_env.location.logs),
            location_redis: C!(app_env.location.redis),
            location_photo_converted: C!(app_env.location.photo_converted),
            location_photo_original: C!(app_env.location.photo_original),
            location_public: C!(app_env.location.public),
            location_temp: C!(app_env.location.temp),
            pg_database: C!(app_env.postgres.database),
            pg_host: C!(app_env.postgres.host),
            pg_password: C!(app_env.postgres.password),
            pg_port: app_env.postgres.port,
            pg_user: C!(app_env.postgres.user),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BackupType {
    SqlOnly,
    Full,
}

impl fmt::Display for BackupType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let disp = match self {
            Self::Full => "LOGS_PHOTOS_REDIS_SQL",
            Self::SqlOnly => "LOGS_REDIS_SQL",
        };
        write!(f, "{disp}")
    }
}

impl BackupType {
    /// Generate a filename for the backup
    pub fn gen_name(&self) -> String {
        let now_utc = now_utc();
        let suffix = gen_random_hex(8);
        let date = format!(
            "{:0>4}-{:0>2}-{:0>2}",
            now_utc.year(),
            now_utc.month(),
            now_utc.day()
        );
        let current_time = (now_utc.hour(), now_utc.minute(), now_utc.second());
        let time = format!(
            "{:0>2}.{:0>2}.{:0>2}",
            current_time.0, current_time.1, current_time.2
        );
        format!("mealpedant_{date}_{time}_{self}_{suffix}.tar.age")
    }
}
enum Programs {
    Age,
    Find,
    Gzip,
    PgDump,
    Tar,
}

impl fmt::Display for Programs {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let disp = match self {
            Self::Age => "age",
            Self::Find => "find",
            Self::Gzip => "gzip",
            Self::PgDump => "pg_dump",
            Self::Tar => "tar",
        };
        write!(f, "{disp}")
    }
}

/// Remove the temporary pgpass file when it goes out of scope
struct PgpassGuard {
    path: PathBuf,
}

impl Drop for PgpassGuard {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_file(&self.path)
            && e.kind() != ErrorKind::NotFound
        {
            error!(%e, "unable to remove temporary pgpass file");
        }
    }
}

/// Write a temporary pgpass file with 0o600 permissions
async fn write_pgpass(backup_env: &BackupEnv, temp_dir: &str) -> Result<PgpassGuard, ApiError> {
    let file_path = PathBuf::from(temp_dir).join("pgpass");

    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&file_path)
        .await?;
    let guard = PgpassGuard { path: file_path };

    file.write_all(
        format!(
            "{}:{}:{}:{}:{}",
            backup_env.pg_host,
            backup_env.pg_port,
            backup_env.pg_database,
            backup_env.pg_user,
            backup_env.pg_password
        )
        .as_bytes(),
    )
    .await?;
    file.flush().await?;
    Ok(guard)
}

/// Use pg_dump to create a .tar backup of the database, then gzip result
async fn pg_dump(backup_env: &BackupEnv, temp_dir: &str) -> Result<ExitStatus, ApiError> {
    let pg_dump_tar = format!("{temp_dir}/pg_dump.tar");
    //  Removing leading `/' from member names
    let pg_dump_args = [
        "-U",
        &backup_env.pg_user,
        "-p",
        &backup_env.pg_port.to_string(),
        "-d",
        &backup_env.pg_database,
        "-h",
        &backup_env.pg_host,
        "--no-owner",
        "-F",
        "t",
        "-f",
        &pg_dump_tar,
    ];
    let pgpass = write_pgpass(backup_env, temp_dir).await?;
    let dump = tokio::process::Command::new(Programs::PgDump.to_string())
        .args(pg_dump_args)
        .env("PGPASSFILE", &pgpass.path)
        .spawn()?
        .wait()
        .await?;

    if dump.success() {
        Ok(tokio::process::Command::new(Programs::Gzip.to_string())
            .arg(&pg_dump_tar)
            .spawn()?
            .wait()
            .await?)
    } else {
        Ok(dump)
    }
}

/// Use age to encrypt a tar, or tar.gz, file
async fn encrypt_backup(
    backup_env: &BackupEnv,
    final_backup_location: &str,
    combined: &str,
) -> Result<(), ApiError> {
    let age_args = [
        "-r",
        &backup_env.backup_age,
        "-o",
        final_backup_location,
        combined,
    ];

    tokio::process::Command::new(Programs::Age.to_string())
        .args(age_args)
        .spawn()?
        .wait()
        .await?;
    Ok(())
}

/// Delete any backup files that are older than 6 days
async fn delete_old(backup_env: &BackupEnv) -> Result<(), ApiError> {
    let find_args = [
        &backup_env.location_backup,
        "-type",
        "f",
        "-name",
        "*.age",
        "-mtime",
        "+6",
        "-delete",
    ];
    tokio::process::Command::new(Programs::Find.to_string())
        .args(find_args)
        .spawn()?
        .wait()
        .await?;
    Ok(())
}

/// tar & gzip the redis.db file
async fn tar_redis(backup_env: &BackupEnv, temp_dir: &str) -> Result<(), ApiError> {
    let redis_temp_tar = format!("{temp_dir}/redis.tar");
    let args = [
        "-C",
        &backup_env.location_redis,
        "-cf",
        &redis_temp_tar,
        "dump.rdb",
    ];

    let tar = tokio::process::Command::new(Programs::Tar.to_string())
        .args(args)
        .spawn()?
        .wait()
        .await?;

    if tar.success() {
        tokio::process::Command::new(Programs::Gzip.to_string())
            .arg(&redis_temp_tar)
            .spawn()?
            .wait()
            .await?;
    }
    Ok(())
}

/// tar & gzip the api.log file
async fn tar_log(backup_env: &BackupEnv, temp_dir: &str) -> Result<(), ApiError> {
    let log_names = get_log_names(&backup_env.location_logs).await?;
    let log_temp_tar = format!("{temp_dir}/logs.tar");

    let mut args = vec!["-cf", &log_temp_tar, "-C", &backup_env.location_logs];
    args.extend(log_names.iter().map(String::as_str));

    let tar = tokio::process::Command::new(Programs::Tar.to_string())
        .args(args)
        .spawn()?
        .wait()
        .await?;

    if tar.success() {
        tokio::process::Command::new(Programs::Gzip.to_string())
            .arg(&log_temp_tar)
            .spawn()?
            .wait()
            .await?;
    }
    Ok(())
}

/// Split a absolute location into a path and dir name, for nicer tar hierarchy
fn get_tar_path_name(x: &str) -> (String, String) {
    let path_buf = PathBuf::from(x);
    let mut file_path = path_buf.components();
    let name = file_path.next_back().map_or_else(
        || S!("."),
        |i| {
            i.as_os_str()
                .to_os_string()
                .into_string()
                .unwrap_or_else(|_| S!("."))
        },
    );
    let file_path = file_path.collect::<PathBuf>().display().to_string();
    (file_path, name)
}

/// tar the public dir
async fn tar_static(backup_env: &BackupEnv, temp_dir: &str) -> Result<(), ApiError> {
    let public_temp_tar = format!("{temp_dir}/static.tar");

    let public = get_tar_path_name(&backup_env.location_public);
    let original = get_tar_path_name(&backup_env.location_photo_original);
    let converted = get_tar_path_name(&backup_env.location_photo_converted);

    let args = [
        "-cf",
        &public_temp_tar,
        "-C",
        &public.0,
        &public.1,
        "-C",
        &original.0,
        &original.1,
        "-C",
        &converted.0,
        &converted.1,
    ];

    tokio::process::Command::new(Programs::Tar.to_string())
        .args(args)
        .spawn()?
        .wait()
        .await?;
    Ok(())
}

/// Combine files into a single tar, if sql_only then also gzip this output
async fn combine_files(temp_dir: &str, backup_type: BackupType) -> Result<(), ApiError> {
    let combined_tar = format!("{temp_dir}/combined.tar");

    let mut args = vec![
        "-C",
        temp_dir,
        "-cf",
        &combined_tar,
        "redis.tar.gz",
        "pg_dump.tar.gz",
        "logs.tar.gz",
    ];

    if backup_type == BackupType::Full {
        args.push("static.tar");
    }

    tokio::process::Command::new(Programs::Tar.to_string())
        .args(args)
        .spawn()?
        .wait()
        .await?;
    Ok(())
}
// Combine this and full _backup, only difference should be inclusion of photos, and also the gzip, or not, in the case of full backup
// Return name of new backup?
// TODO this is causing memory issues
async fn _create_backup(
    backup_env: &BackupEnv,
    backup_type: BackupType,
    temp_dir: &str,
) -> Result<(), ApiError> {
    let final_output_name = backup_type.gen_name();

    let final_backup_location = format!("{}/{final_output_name}", backup_env.location_backup);

    // This is failing
    tokio::fs::create_dir(&temp_dir).await?;
    let combined = format!("{temp_dir}/combined.tar");

    // handle each individually?
    if backup_type == BackupType::Full {
        tar_static(backup_env, temp_dir).await?;
    }

    tar_redis(backup_env, temp_dir).await?;
    tar_log(backup_env, temp_dir).await?;
    pg_dump(backup_env, temp_dir).await?;

    combine_files(temp_dir, backup_type).await?;
    encrypt_backup(backup_env, &final_backup_location, &combined).await?;

    Ok(())
}

// Combine this and full _backup, only difference should be inclusion of photos, and also the gzip, or not, in the case of full backup
// Return name of new backup?
// TODO this is causing memory issues
pub async fn create_backup(
    backup_env: &BackupEnv,
    backup_type: BackupType,
) -> Result<(), ApiError> {
    let temp_dir = format!("{}/{}", backup_env.location_temp, gen_random_hex(8));
    let creation_result = _create_backup(backup_env, backup_type, &temp_dir).await;

    tokio::fs::remove_dir_all(temp_dir).await?;
    delete_old(backup_env).await?;
    creation_result
}

/// cargo watch -q -c -w src/ -x 'test backup -- --test-threads=1 --nocapture'
#[cfg(test)]
#[expect(clippy::unwrap_used)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use crate::servers::api_tests::setup;

    use super::*;

    #[tokio::test]
    async fn pgpass_is_private_and_removed_on_drop() {
        let temp_dir = std::env::temp_dir().join(gen_random_hex(8));
        std::fs::create_dir(&temp_dir).unwrap();
        let backup_env = BackupEnv {
            backup_age: String::new(),
            location_backup: String::new(),
            location_logs: String::new(),
            location_redis: String::new(),
            location_public: String::new(),
            location_photo_original: String::new(),
            location_photo_converted: String::new(),
            location_temp: String::new(),
            pg_database: String::from("db"),
            pg_host: String::from("localhost"),
            pg_password: String::from("secret"),
            pg_port: 5432,
            pg_user: String::from("user"),
        };

        let path = {
            let guard = write_pgpass(&backup_env, &temp_dir.display().to_string())
                .await
                .unwrap();
            let mode = std::fs::metadata(&guard.path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
            guard.path.clone()
        };

        assert!(!path.exists());
        std::fs::remove_dir_all(temp_dir).unwrap();
    }

    #[tokio::test]
    async fn backup_sql_only() {
        let setup = setup().await;

        let backup_env = BackupEnv::new(&setup.app_env);
        let result = create_backup(&backup_env, BackupType::SqlOnly).await;
        assert!(result.is_ok());

        // Assert that only single backup created
        let number_backups = std::fs::read_dir(&setup.app_env.location.backup)
            .unwrap()
            .count();
        assert_eq!(number_backups, 1);

        // Assert is between 1mb and 5mb in size
        for i in std::fs::read_dir(&setup.app_env.location.backup).unwrap() {
            assert!(i.as_ref().unwrap().metadata().unwrap().len() > 800_000);
            assert!(i.unwrap().metadata().unwrap().len() < 5_000_000);
        }
    }

    #[tokio::test]
    async fn backup_full() {
        let setup = setup().await;
        let backup_env = BackupEnv::new(&setup.app_env);

        let result = create_backup(&backup_env, BackupType::Full).await;

        assert!(result.is_ok());

        // Assert that only single backup created
        let number_backups = std::fs::read_dir(&setup.app_env.location.backup)
            .unwrap()
            .count();
        assert_eq!(number_backups, 1);

        // Assert is in a 50mb range, need to change due to the number of photos increases
        for i in std::fs::read_dir(&setup.app_env.location.backup).unwrap() {
            assert!((750_000_000..=850_000_000).contains(&i.unwrap().metadata().unwrap().len()));
        }
    }
}
