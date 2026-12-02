use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained();
            table.string("slug").unique();
            table.json("title");
            table.json("excerpt");
            table.json("body");
            table.timestamp("published_at").nullable().index();
            table.timestamps();
        })
        .await
}
