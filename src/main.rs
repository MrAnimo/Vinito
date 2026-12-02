mod wine;

use wine::Wine;

fn main() {
    let wine = Wine::new(
        "Cabernet Sauvignon",
        "Example Winery",
        Some(2020),
        Some("Maipo Valley".to_string()),
        Some("First Vinito test record".to_string()),
    );

    let json = serde_json::to_string_pretty(&wine)
        .expect("Failed to serialize wine");

    println!("{json}");
}
