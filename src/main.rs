use rand::{rng, seq::SliceRandom};
use std::collections::btree_map::Values;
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

    fn shuffle(&mut self) {
        let mut rng_e = rng();
        self.cards.shuffle(&mut rng_e)
    }

    fn deal(&mut self, num_cards: usize) -> Vec<String> {
        self.cards.split_off(self.cards.len() - num_cards)
    }
}
fn main() {
    let mut deck = Deck::new();
    println!("Hello, world! {:#?}", deck);
    deck.shuffle();
    let cards = deck.deal(3);
    println!("card {:#?}", cards);
    println!("Hello, world 2! {:#?}", deck);
}
