use laravel::db::Transaction;

/// Spatie Permission tables: roles, permissions and their pivots.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    spatie_permission::migrate(tx).await
}
