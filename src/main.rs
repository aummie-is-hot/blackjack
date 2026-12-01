/*
By: Aum Markandey
Date: 2026-11-09
Program Details: A blackjack game. Place a bet, press Deal, then Hit or Stand.
The dealer draws until he has at least 16, then the winner gets paid.


*/

mod ui;
mod utils;
use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use crate::ui::text_button::TextButton;
use crate::ui::text_input::TextInput;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;
use miniquad::date;
use crate::utils::scale::use_virtual_resolution;
/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "black jack".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(date::now() as u64);
    let tm = TextureManager::new();
    tm.preload_with_loading_screen(
        &[
            "assets/card_front.png",
            "assets/card_back.png",
            "assets/2_of_clubs.png",
            "assets/2_of_diamonds.png",
            "assets/2_of_hearts.png",
            "assets/2_of_spades.png",
            "assets/3_of_clubs.png",
            "assets/3_of_diamonds.png",
            "assets/3_of_hearts.png",
            "assets/3_of_spades.png",
            "assets/4_of_clubs.png",
            "assets/4_of_diamonds.png",
            "assets/4_of_hearts.png",
            "assets/4_of_spades.png",
            "assets/5_of_clubs.png",
            "assets/5_of_diamonds.png",
            "assets/5_of_hearts.png",
            "assets/5_of_spades.png",
            "assets/6_of_clubs.png",
            "assets/6_of_diamonds.png",
            "assets/6_of_hearts.png",
            "assets/6_of_spades.png",
            "assets/7_of_clubs.png",
            "assets/7_of_diamonds.png",
            "assets/7_of_hearts.png",
            "assets/7_of_spades.png",
            "assets/8_of_clubs.png",
            "assets/8_of_diamonds.png",
            "assets/8_of_hearts.png",
            "assets/8_of_spades.png",
            "assets/9_of_clubs.png",
            "assets/9_of_diamonds.png",
            "assets/9_of_hearts.png",
            "assets/9_of_spades.png",
            "assets/10_of_clubs.png",
            "assets/10_of_diamonds.png",
            "assets/10_of_hearts.png",
            "assets/10_of_spades.png",
            "assets/ace_of_clubs.png",
            "assets/ace_of_diamonds.png",
            "assets/ace_of_hearts.png",
            "assets/ace_of_spades.png",
            "assets/jack_of_clubs2.png",
            "assets/jack_of_diamonds2.png",
            "assets/jack_of_hearts2.png",
            "assets/jack_of_spades2.png",
            "assets/queen_of_clubs2.png",
            "assets/queen_of_diamonds2.png",
            "assets/queen_of_hearts2.png",
            "assets/queen_of_spades2.png",
            "assets/king_of_clubs2.png",
            "assets/king_of_diamonds2.png",
            "assets/king_of_hearts2.png",
            "assets/king_of_spades2.png",
        ],
        None,
        None,
    )
    .await;
    // All 52 cards
    let all_cards = [
        "assets/2_of_clubs.png",
        "assets/2_of_diamonds.png",
        "assets/2_of_hearts.png",
        "assets/2_of_spades.png",
        "assets/3_of_clubs.png",
        "assets/3_of_diamonds.png",
        "assets/3_of_hearts.png",
        "assets/3_of_spades.png",
        "assets/4_of_clubs.png",
        "assets/4_of_diamonds.png",
        "assets/4_of_hearts.png",
        "assets/4_of_spades.png",
        "assets/5_of_clubs.png",
        "assets/5_of_diamonds.png",
        "assets/5_of_hearts.png",
        "assets/5_of_spades.png",
        "assets/6_of_clubs.png",
        "assets/6_of_diamonds.png",
        "assets/6_of_hearts.png",
        "assets/6_of_spades.png",
        "assets/7_of_clubs.png",
        "assets/7_of_diamonds.png",
        "assets/7_of_hearts.png",
        "assets/7_of_spades.png",
        "assets/8_of_clubs.png",
        "assets/8_of_diamonds.png",
        "assets/8_of_hearts.png",
        "assets/8_of_spades.png",
        "assets/9_of_clubs.png",
        "assets/9_of_diamonds.png",
        "assets/9_of_hearts.png",
        "assets/9_of_spades.png",
        "assets/10_of_clubs.png",
        "assets/10_of_diamonds.png",
        "assets/10_of_hearts.png",
        "assets/10_of_spades.png",
        "assets/ace_of_clubs.png",
        "assets/ace_of_diamonds.png",
        "assets/ace_of_hearts.png",
        "assets/ace_of_spades.png",
        "assets/jack_of_clubs2.png",
        "assets/jack_of_diamonds2.png",
        "assets/jack_of_hearts2.png",
        "assets/jack_of_spades2.png",
        "assets/queen_of_clubs2.png",
        "assets/queen_of_diamonds2.png",
        "assets/queen_of_hearts2.png",
        "assets/queen_of_spades2.png",
        "assets/king_of_clubs2.png",
        "assets/king_of_diamonds2.png",
        "assets/king_of_hearts2.png",
        "assets/king_of_spades2.png",
    ];
    let mut deck: Vec<String> = Vec::new();

    // The cards in each hand
    let mut player_hand: Vec<String> = Vec::new();
    let mut dealer_hand: Vec<String> = Vec::new();

    let mut money = 1000.0;
    let mut bet = 0.0;
    let mut lbl_money = Label::new("Money: ", 50.0, 580.0, 40);
    let mut lbl_title = Label::new("Blackjack", 380.0, 70.0, 60);
    let mut lbl_dealer = Label::new("Dealers Hand:", 0.0, 150.0, 40);
    let mut lbl_player = Label::new("Your Hand:", 0.0, 350.0, 40);
    let mut lbl_dealer_score = Label::new("", 0.0, 190.0, 40);
    let mut lbl_player_score = Label::new("", 0.0, 390.0, 40);
    let mut lbl_result = Label::new("", 770.0, 320.0, 36);
    lbl_money.with_colors(WHITE, Some(DARKGREEN));
    lbl_title.with_colors(WHITE, Some(DARKGREEN));
    lbl_dealer.with_colors(WHITE, Some(DARKGREEN));
    lbl_player.with_colors(WHITE, Some(DARKGREEN));
    lbl_dealer_score.with_colors(WHITE, Some(DARKGREEN));
    lbl_player_score.with_colors(WHITE, Some(DARKGREEN));
    lbl_result.with_colors(YELLOW, Some(DARKGREEN));
    let mut btn_stand = TextButton::new(400.0, 670.0, 200.0, 60.0, "Stand", WHITE, GREEN, 30);
    let mut btn_hit = TextButton::new(650.0, 670.0, 200.0, 60.0, "Hit", WHITE, BLUE, 30);
    let mut btn_deal = TextButton::new(150.0, 670.0, 200.0, 60.0, "Deal", WHITE, PURPLE, 30);
    let mut btn_exit = TextButton::new(820.0, 540.0, 200.0, 60.0, "Exit", WHITE, RED, 30);
    let mut txt_input = TextInput::new(400.0, 550.0, 200.0, 40.0, 25.0);
    txt_input.set_allowed_chars("0123456789");
    txt_input.set_prompt("Input bet amount");
    btn_stand.with_text_color(BLACK); // Sets the normal text color
    btn_stand.with_hover_text_color(WHITE);
    btn_hit.with_text_color(BLACK); // Sets the normal text color
    btn_hit.with_hover_text_color(WHITE);
    btn_deal.with_text_color(BLACK); // Sets the normal text color
    btn_deal.with_hover_text_color(WHITE);
    btn_exit.with_text_color(BLACK); // Sets the normal text color
    btn_exit.with_hover_text_color(WHITE);
    txt_input.set_max_chars(20).set_allowed_chars("1234567890.");
    // Hit and Stand only work once the cards are dealt
    btn_hit.enabled = false;
    btn_stand.enabled = false;
    let mut player_score = 0;
    let mut dealer_score = 0;
    loop {
          use_virtual_resolution(1024.0, 768.0);
        clear_background(DARKGREEN);
        //draw_grid(50.0, BROWN);

        draw_rectangle(0.0, 630.0, 1200.0, 300.0, DARKGRAY);

        if btn_deal.click() {
            let bet_amount = txt_input.get_text();
            if txt_input.get_text().is_empty() {
                txt_input.set_prompt("INPUT BET AMOUNT");
            } else {
                if let Ok(bet_amount) = bet_amount.trim().parse::<f64>() {
                    if bet_amount > money {
                        txt_input.set_text("");
                        txt_input.set_prompt("INSUFFICENT FUNDS");
                    } else {
                        money -= bet_amount;
                        bet = bet_amount;
                        txt_input.set_prompt("Input bet amount");
                        txt_input.set_text("");
                        btn_deal.enabled = false;
                        btn_hit.enabled = true;
                        btn_stand.enabled = true;
                        lbl_result.set_text("");

                        // Make a new deck
                        deck.clear();
                        for card in all_cards {
                            deck.push(card.to_string());
                        }

                        // Give 2 cards to the player and 2 to the dealer
                        player_hand.clear();
                        dealer_hand.clear();
                        player_hand.push(draw_card(&mut deck));
                        player_hand.push(draw_card(&mut deck));
                        dealer_hand.push(draw_card(&mut deck));
                        dealer_hand.push(draw_card(&mut deck));
                        player_score = hand_score(&player_hand);
                        dealer_score = hand_score(&dealer_hand);
                    }
                }
            }
        }
        if btn_hit.click() {
            player_hand.push(draw_card(&mut deck));
            player_score = hand_score(&player_hand);

            // Over 21 means you lose
            if player_score > 21 {
                lbl_result.set_text("Bust! You lose");
                btn_hit.enabled = false;
                btn_stand.enabled = false;
                btn_deal.enabled = true;
            }
        }
        if btn_stand.click() {
            btn_hit.enabled = false;
            btn_stand.enabled = false;
            btn_deal.enabled = true;

            // Dealers turn, he keeps taking cards until he has 16 or more
            while dealer_score < 16 {
                dealer_hand.push(draw_card(&mut deck));
                dealer_score = hand_score(&dealer_hand);
            }

            // Who won?
            if dealer_score > 21 {
                lbl_result.set_text("Dealer busts! You win");
                money += bet * 2.0;
            } else if player_score > dealer_score {
                lbl_result.set_text("You win!");
                money += bet * 2.0;
            } else if player_score == dealer_score {
                lbl_result.set_text("Tie");
                money += bet;
            } else {
                lbl_result.set_text("Dealer wins");
            }
        }
        if btn_exit.click() {
            break;
        }
        // Draw the players cards in a row
        for i in 0..player_hand.len() {
            let x = 270.0 + 110.0 * i as f32;
            let card = StillImage::from_preload(tm.get_preload(&player_hand[i]).unwrap(), 100.0, 200.0, x, 320.0, true, 1.0);
            card.draw();
        }
        // Draw the dealers cards in a row
        for i in 0..dealer_hand.len() {
            let x = 270.0 + 110.0 * i as f32;
            let mut file = dealer_hand[i].clone();
            // Keep the dealers second card face down until the round is over
            if i == 1 && btn_deal.enabled == false {
                file = "assets/card_back.png".to_string();
            }
            let card = StillImage::from_preload(tm.get_preload(&file).unwrap(), 100.0, 200.0, x, 100.0, true, 1.0);
            card.draw();
        }
        if player_hand.len() > 0 {
            lbl_player_score.set_text(&format!("Score: {}", player_score));
            // Don't show the dealers score until his card is flipped
            if btn_deal.enabled {
                lbl_dealer_score.set_text(&format!("Score: {}", dealer_score));
            } else {
                lbl_dealer_score.set_text("Score: ?");
            }
            lbl_player_score.draw();
            lbl_dealer_score.draw();
        }
        lbl_result.draw();
        lbl_dealer.draw();
        lbl_player.draw();
        lbl_title.draw();
        txt_input.draw();
        lbl_money.set_text(&format!("Money: {:.2}", money));
        lbl_money.draw();
        next_frame().await;
    }
}

/// Picks a random card, takes it out of the deck and returns it
fn draw_card(deck: &mut Vec<String>) -> String {
    let number = rand::gen_range(0, deck.len());
    let card = deck[number].clone();
    deck.remove(number);
    return card;
}

/// How many points one card is worth
fn card_value(card: &String) -> i32 {
    if card.contains("ace") {
        return 11;
    } else if card.contains("jack") || card.contains("queen") || card.contains("king") || card.contains("10_") {
        return 10;
    } else if card.contains("9_") {
        return 9;
    } else if card.contains("8_") {
        return 8;
    } else if card.contains("7_") {
        return 7;
    } else if card.contains("6_") {
        return 6;
    } else if card.contains("5_") {
        return 5;
    } else if card.contains("4_") {
        return 4;
    } else if card.contains("3_") {
        return 3;
    } else {
        return 2;
    }
}

/// Adds up all the cards in a hand
fn hand_score(hand: &Vec<String>) -> i32 {
    let mut score = 0;
    let mut aces = 0;
    for card in hand {
        score = score + card_value(card);
        if card.contains("ace") {
            aces = aces + 1;
        }
    }
    // An ace can be 1 instead of 11 if we went over 21
    while score > 21 && aces > 0 {
        score = score - 10;
        aces = aces - 1;
    }
    return score;
}
