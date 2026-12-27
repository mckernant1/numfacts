use crate::facts::NumberFact;
use comfy_table::presets::UTF8_FULL_CONDENSED;
use comfy_table::{Attribute, Cell, Color, ContentArrangement, Table};

pub mod cli;
pub mod facts;
mod util;

fn rarity_color(points: u32) -> Color {
    match points {
        300.. => Color::Yellow,      // Mythic / Legendary
        100..=299 => Color::Magenta, // Rare
        40..=99 => Color::Cyan,      // Uncommon
        _ => Color::Grey,            // Common
    }
}

pub fn get_table(num: u32, mut facts: Vec<NumberFact>) -> Table {
    facts.sort_by_key(|f| f.rarity_points());
    let mut table = Table::new();
    table
        .load_style(UTF8_FULL_CONDENSED)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Category").add_attribute(Attribute::Bold),
            Cell::new("Fact").add_attribute(Attribute::Bold),
            Cell::new("Rarity").add_attribute(Attribute::Bold),
        ]);

    for fact in &facts {
        let pts = fact.rarity_points();
        let category: &'static str = fact.get_category().into();
        table.add_row(vec![
            Cell::new(category),
            Cell::new(fact.flavor_text(num)),
            Cell::new(format!("+{pts} pts"))
                .fg(rarity_color(pts))
                .add_attribute(Attribute::Bold),
        ]);
    }
    table
}
