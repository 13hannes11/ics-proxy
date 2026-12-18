use actix_web::web;
use chrono::DateTime;
use chrono::Duration;
use chrono::Utc;
use sqlx::{Any, Pool, Row};
use std::time::SystemTime;

// Change to strings if to much headache
pub struct Link {
    pub uuid: String,
    pub destination: String,
}

impl Link {
    pub async fn find_by_uuid(
        uuid: String,
        pool: web::Data<Pool<Any>>,
    ) -> Result<Link, sqlx::Error> {
        let now = <SystemTime as Into<DateTime<Utc>>>::into(SystemTime::now()).to_rfc3339();
        let mut tx = pool.begin().await?;
        println!("{now} find by uuid {uuid}");
        let rec = sqlx::query(
            "SELECT uuid AS uuid, destination AS destination FROM links WHERE uuid = $1",
        )
        .bind(&uuid)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("UPDATE links SET last_used = $1 WHERE uuid = $2")
            .bind(&now)
            .bind(&uuid)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;

        Ok(Link {
            uuid: rec.try_get("uuid")?,
            destination: rec.try_get("destination")?,
        })
    }
    pub async fn update(link: Link, pool: web::Data<Pool<Any>>) -> Result<Link, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let now = <SystemTime as Into<DateTime<Utc>>>::into(SystemTime::now()).to_rfc3339();
        sqlx::query("UPDATE links SET destination = $2, last_used = $3 WHERE uuid = $1;")
            .bind(&link.uuid)
            .bind(&link.destination)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        println!("{} update uuid {}", now, link.uuid);
        tx.commit().await?;

        Ok(link)
    }
    pub async fn create(link: Link, pool: web::Data<Pool<Any>>) -> Result<Link, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let now = <SystemTime as Into<DateTime<Utc>>>::into(SystemTime::now()).to_rfc3339();
        sqlx::query("INSERT INTO links (uuid, destination, last_used) VALUES ($1, $2, $3);")
            .bind(&link.uuid)
            .bind(&link.destination)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        println!("{} create uuid {}", now, link.uuid);
        tx.commit().await?;

        Ok(link)
    }

    pub async fn delete(uuid: String, pool: web::Data<Pool<Any>>) -> Result<u64, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let result = sqlx::query("DELETE FROM links WHERE uuid = $1;")
            .bind(&uuid)
            .execute(&mut *tx)
            .await?;
        let now = <SystemTime as Into<DateTime<Utc>>>::into(SystemTime::now()).to_rfc3339();
        println!("{} delete uuid {}", now, uuid);
        tx.commit().await?;

        Ok(result.rows_affected())
    }
}

pub async fn delete_old_entries(pool: &Pool<Any>) -> Result<u64, sqlx::Error> {
    let ninety_days_ago = Utc::now() - Duration::days(90);
    let ninety_days_ago_str = ninety_days_ago.to_rfc3339();

    let mut tx = pool.begin().await?;
    println!(
        "{} deleting entries older than {}",
        Utc::now().to_rfc3339(),
        ninety_days_ago_str
    );

    let result = sqlx::query("DELETE FROM links WHERE last_used < $1")
        .bind(&ninety_days_ago_str)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    Ok(result.rows_affected())
}
