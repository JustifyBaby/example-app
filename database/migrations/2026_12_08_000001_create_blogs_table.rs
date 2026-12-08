use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blogs", |table| {
            table.string("id").primary();
            table.string("title");
            table.text("body");
            table.string("author");
            table.timestamps();
        })
        .await
}
