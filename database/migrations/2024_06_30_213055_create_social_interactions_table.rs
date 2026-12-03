use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("social_interactions", |table| {
            table.id();
            table.nullable_morphs("interactor");
            table.nullable_morphs("interactable");
            table.boolean("saved").default(false);
            table.integer("votes").default(0);
            table.boolean("liked").default(false);
            table.boolean("disliked").default(false);
            table.tiny_integer("reaction").nullable().default(0);
            table.timestamps();
        })
        .await
}
