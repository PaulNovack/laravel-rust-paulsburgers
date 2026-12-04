use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("menu_items", |table| {
            table.big_integer("item_number").default(0);
            table.index(["menu_id", "item_number"]);
        })
        .await?;

    let rows = db::query!(
        tx,
        "SELECT menu_items.id, menus.restaurant_id \
         FROM menu_items \
         LEFT JOIN menus ON menus.id = menu_items.menu_id \
         ORDER BY menus.restaurant_id, menu_items.id"
    )
    .select()
    .await?;
    let mut next_item_number = std::collections::HashMap::<i64, i64>::new();

    for row in rows {
        let id: i64 = row.try_get("id")?;
        let restaurant_id: Option<i64> = row.try_get("restaurant_id")?;
        let item_number = if let Some(restaurant_id) = restaurant_id {
            let next = next_item_number.entry(restaurant_id).or_insert(0);
            *next += 1;
            *next
        } else {
            id
        };

        db::query!(tx, "UPDATE menu_items SET item_number = {item_number} WHERE id = {id}")
            .statement()
            .await?;
    }

    Ok(())
}
