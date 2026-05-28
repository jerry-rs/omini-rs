
#[derive(Clone, Debug)]
pub(crate) struct AppState{
    pub(crate) pool: sqlx::SqlitePool,
}