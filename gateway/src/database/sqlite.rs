use crate::sensors::measurement::Measurement;
use chrono::{DateTime, SecondsFormat, Utc};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};

pub async fn connect() -> Result<SqlitePool, sqlx::Error> {
    let database_path = std::env::var("DATABASE_PATH")
        .unwrap_or_else(|_| "gateway.db".to_string());

    let options = SqliteConnectOptions::new()
        .filename(database_path)
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    Ok(pool)
}

pub async fn initialize(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS measurements (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            sensor TEXT NOT NULL,
            value REAL NOT NULL,
            unit TEXT NOT NULL,
            timestamp TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}

/*for persisting one validated sensor measurement into
the SQLITE database */

pub async fn insert_measurement(
    pool: &SqlitePool,
    measurement: &Measurement,
) -> Result<(), sqlx::Error> {
    let timestamp: DateTime<Utc> = measurement.timestamp.into();

    let timestamp = timestamp.to_rfc3339_opts(SecondsFormat::Millis, true);

    sqlx::query(
        r#"
        INSERT INTO measurements (sensor, value, unit, timestamp)
        VALUES (?, ?, ?, ?)
        "#,
    )
    .bind(&measurement.sensor)
    .bind(measurement.value)
    .bind(&measurement.unit)
    .bind(timestamp)
    .execute(pool)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[tokio::test]
    async fn inserts_measurement_successfully() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();

        initialize(&pool).await.unwrap();

        let measurement = Measurement {
            sensor: "Temperature".to_string(),
            value: 24.5,
            unit: "°C".to_string(),
            timestamp: SystemTime::now(),
        };

        insert_measurement(&pool, &measurement).await.unwrap();

        let stored = sqlx::query_as::<_, (String, f64, String)>(
            "SELECT sensor, value, unit FROM measurements",
        )
        .fetch_one(&pool)
        .await
        .unwrap();

        assert_eq!(stored.0, "Temperature");
        assert_eq!(stored.1, 24.5);
        assert_eq!(stored.2, "°C");
    }
}
