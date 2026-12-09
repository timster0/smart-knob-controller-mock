//! SQLite persistence (profiles and their last value, plus small key/value settings).

use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

use crate::profiles::ProfileKind;
use crate::schema::{profiles, settings};

const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

pub const SETTING_ACTIVE_PROFILE: &str = "active_profile";

pub type DbResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = profiles)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct ProfileRow {
    pub id: i32,
    pub kind: String,
    pub name: String,
    pub sort_order: i32,
    pub value: Option<f64>,
}

#[derive(Insertable)]
#[diesel(table_name = profiles)]
struct NewProfile<'a> {
    kind: &'a str,
    name: &'a str,
    sort_order: i32,
    value: Option<f64>,
}

pub struct Db {
    conn: SqliteConnection,
}

impl Db {
    /// Opens (or creates) the database at `url` and runs pending migrations.
    /// Use `":memory:"` for tests.
    pub fn open(url: &str) -> DbResult<Self> {
        let mut conn = SqliteConnection::establish(url)?;
        conn.run_pending_migrations(MIGRATIONS)?;
        Ok(Self { conn })
    }

    /// Inserts one profile of every kind if there are none yet.
    pub fn seed_defaults(&mut self) -> DbResult<()> {
        let count: i64 = profiles::table.count().get_result(&mut self.conn)?;
        if count == 0 {
            for kind in ProfileKind::ALL {
                self.insert_profile(kind, kind.default_name())?;
            }
        }
        Ok(())
    }

    pub fn load_profiles(&mut self) -> DbResult<Vec<ProfileRow>> {
        Ok(profiles::table
            .order((profiles::sort_order.asc(), profiles::id.asc()))
            .select(ProfileRow::as_select())
            .load(&mut self.conn)?)
    }

    pub fn insert_profile(&mut self, kind: ProfileKind, name: &str) -> DbResult<ProfileRow> {
        let next_order: Option<i32> = profiles::table
            .select(diesel::dsl::max(profiles::sort_order))
            .first(&mut self.conn)?;
        Ok(diesel::insert_into(profiles::table)
            .values(NewProfile {
                kind: kind.as_str(),
                name,
                sort_order: next_order.map_or(0, |o| o + 1),
                value: None,
            })
            .returning(ProfileRow::as_returning())
            .get_result(&mut self.conn)?)
    }

    pub fn update_value(&mut self, id: i32, value: f64) -> DbResult<()> {
        diesel::update(profiles::table.find(id))
            .set(profiles::value.eq(Some(value)))
            .execute(&mut self.conn)?;
        Ok(())
    }

    pub fn rename_profile(&mut self, id: i32, name: &str) -> DbResult<()> {
        diesel::update(profiles::table.find(id))
            .set(profiles::name.eq(name))
            .execute(&mut self.conn)?;
        Ok(())
    }

    pub fn delete_profile(&mut self, id: i32) -> DbResult<()> {
        diesel::delete(profiles::table.find(id)).execute(&mut self.conn)?;
        Ok(())
    }

    pub fn get_setting(&mut self, key: &str) -> DbResult<Option<String>> {
        Ok(settings::table
            .find(key)
            .select(settings::value)
            .first(&mut self.conn)
            .optional()?)
    }

    pub fn set_setting(&mut self, key: &str, value: Option<&str>) -> DbResult<()> {
        match value {
            Some(v) => {
                diesel::replace_into(settings::table)
                    .values((settings::key.eq(key), settings::value.eq(v)))
                    .execute(&mut self.conn)?;
            }
            None => {
                diesel::delete(settings::table.find(key)).execute(&mut self.conn)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_once_and_persists_values() {
        let mut db = Db::open(":memory:").unwrap();
        db.seed_defaults().unwrap();
        db.seed_defaults().unwrap();
        let rows = db.load_profiles().unwrap();
        assert_eq!(rows.len(), ProfileKind::ALL.len());
        db.update_value(rows[0].id, 12.0).unwrap();
        db.delete_profile(rows[1].id).unwrap();
        let rows = db.load_profiles().unwrap();
        assert_eq!(rows.len(), ProfileKind::ALL.len() - 1);
        assert_eq!(rows[0].value, Some(12.0));
    }

    #[test]
    fn settings_round_trip() {
        let mut db = Db::open(":memory:").unwrap();
        assert_eq!(db.get_setting("x").unwrap(), None);
        db.set_setting("x", Some("1")).unwrap();
        db.set_setting("x", Some("2")).unwrap();
        assert_eq!(db.get_setting("x").unwrap().as_deref(), Some("2"));
        db.set_setting("x", None).unwrap();
        assert_eq!(db.get_setting("x").unwrap(), None);
    }
}
