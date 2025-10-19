use std::collections::btree_map::Values;

#[derive(Debug)]
struct Deck {
    cards: Vec<String>,
}
fn main() {
    let suits = ["Hearts","Spades","Diamonds"];
    let values = ["Ace", "Two", "Three"];

    let mut cards = vec![];

    for suit in suits{
        for value in values {
            let card = format!("{} for {}",value, suit);
            cards.push(card);
        }
    }
    let desk = Deck { cards };
    println!("Hello, world! {:#?}", desk);
}
