use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("social_interaction_saves", |table| {
            table.id();
            table.nullable_morphs("interactor");
            table
                .foreign_id("interaction_id")
                .nullable()
                .references("social_interactions")
                .cascade_on_update()
                .null_on_delete();
            table.nullable_morphs("saveable");
            table.boolean("public").default(false);
            table.string("list_name").nullable();
            table.timestamps();
        })
        .await
}
