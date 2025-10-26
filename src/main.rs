use std::collections::btree_map::Values;
use rand::{rng, seq::SliceRandom};
#[derive(Debug)]
struct Deck {
    cards: Vec<String>,
}
impl Deck {
    fn new() -> Self {
        let suits = ["Hearts", "Spades", "Diamonds"];
        let values = ["Ace", "Two", "Three"];

        let mut cards = vec![];

        for suit in suits {
            for value in values {
                let card = format!("{} for {}", value, suit);
                cards.push(card);
            }
        }
        Deck { cards }
    }

    fn shuffle(&mut self){
       let mut rng_e = rng();
       self.cards.shuffle(&mut rng_e)
    }
}
fn main() {
    let mut deck = Deck::new();
    println!("Hello, world! {:#?}", deck);
    deck.shuffle();
    println!("Hello, world 2! {:#?}", deck);
}
