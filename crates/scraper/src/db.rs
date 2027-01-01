//! The database: the migrations in the repo's `migrations/` folder, applied with sqlx.

use sqlx::PgPool;
use sqlx::migrate::{MigrateError, Migrator};

/// Every migration in `migrations/`, built into the binary.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

/// Applies any migration not yet run. Running it again on an up-to-date database changes nothing.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    MIGRATOR.run(pool).await
}
