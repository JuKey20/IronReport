use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("report_batches", |table| {
            table.id();
            table.string("batch_id").unique();
            table.string("organization_id").index();
            table.string("template_id").index();
            table.string("status").default("queued").index();
            table.integer("total_items").default(0);
            table.integer("completed_items").default(0);
            table.boolean("bundle_as_zip").default(false);
            table.string("storage_prefix").nullable();
            table.string("output_path").nullable();
            table.text("error_message").nullable();
            table.timestamps();
        })
        .await
}
