use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("blogs", |table| {
            table
                .foreign_id("created_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table
                .foreign_id("updated_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
        })
        .await?;

    for name in ["blog_authors", "blog_editors"] {
        tx.schema()
            .create(name, |table| {
                table.string("blog_id");
                table
                    .foreign(["blog_id"])
                    .references("blogs", ["id"])
                    .cascade_on_delete();
                table.foreign_id("user_id").constrained().cascade_on_delete();
                table.unique(["blog_id", "user_id"]);
            })
            .await?;
    }

    Ok(())
}
