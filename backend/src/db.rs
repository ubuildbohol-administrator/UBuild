use serde::de::DeserializeOwned;
use sqlx::{PgConnection, PgPool, Postgres, Transaction, postgres::PgPoolOptions, types::Json};
use std::time::Duration;
use uuid::Uuid;

use crate::errors::Result;

#[derive(Clone)]
pub struct Db {
    pub pool: PgPool,
}

pub type Tx = Transaction<'static, Postgres>;

impl Db {
    pub async fn connect(url: &str, max_connections: u32) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .acquire_timeout(Duration::from_secs(5))
            .idle_timeout(Duration::from_secs(300))
            .after_connect(|conn, _| {
                Box::pin(async move {
                    sqlx::raw_sql("set statement_timeout = '10s'; set idle_in_transaction_session_timeout = '15s'").execute(conn).await?;
                    Ok(())
                })
            })
            .connect(url)
            .await?;
        // RLS is only worth something if the role cannot step around it.
        let (privileged,): (bool,) =
            sqlx::query_as("select rolsuper or rolbypassrls from pg_roles where rolname = current_user").fetch_one(&pool).await?;
        if privileged {
            return Err(sqlx::Error::Configuration(
                "DATABASE_URL uses a role that bypasses Row Level Security; connect as ubuild_api".into(),
            ));
        }
        Ok(Self { pool })
    }

    /// Every statement runs inside a transaction that states who is asking.
    /// The setting is transaction-local, so it cannot leak to the next user of the connection.
    pub async fn begin(&self, user: Option<Uuid>) -> Result<Tx> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("select set_config('app.user_id', $1, true)")
            .bind(user.map(|u| u.to_string()).unwrap_or_default())
            .execute(&mut *tx)
            .await?;
        Ok(tx)
    }
}

/// Runs a query whose first column is a jsonb document and decodes it into a typed model.
#[macro_export]
macro_rules! json_all {
    ($conn:expr, $ty:ty, $sql:expr $(, $arg:expr)* $(,)?) => {
        sqlx::query_scalar::<_, sqlx::types::Json<$ty>>($sql)$(.bind($arg))*
            .fetch_all(&mut *$conn).await.map(|rows| rows.into_iter().map(|r| r.0).collect::<Vec<$ty>>())
    };
}
#[macro_export]
macro_rules! json_opt {
    ($conn:expr, $ty:ty, $sql:expr $(, $arg:expr)* $(,)?) => {
        sqlx::query_scalar::<_, sqlx::types::Json<$ty>>($sql)$(.bind($arg))*
            .fetch_optional(&mut *$conn).await.map(|row| row.map(|r| r.0))
    };
}
#[macro_export]
macro_rules! exec {
    ($conn:expr, $sql:expr $(, $arg:expr)* $(,)?) => {
        sqlx::query($sql)$(.bind($arg))*.execute(&mut *$conn).await
    };
}

/// Pages where each row is (document, total).
pub fn split_total<T: DeserializeOwned>(rows: Vec<(Json<T>, i64)>) -> (Vec<T>, i64) {
    let total = rows.first().map_or(0, |r| r.1);
    (rows.into_iter().map(|r| r.0.0).collect(), total)
}

pub async fn ping(conn: &mut PgConnection) -> Result<()> {
    exec!(conn, "select 1")?;
    Ok(())
}
