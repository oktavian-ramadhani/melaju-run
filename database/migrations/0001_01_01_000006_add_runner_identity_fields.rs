use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("running_type").nullable();
            table.string("runner_bio").nullable();
        })
        .await?;

    Ok(())
}
