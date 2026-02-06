use crate::minimax::{Difficulty, Minimax};
use crate::ttt::{Player, TicTacToe};
use std::io;
use std::io::Write;

/// Game mode selection
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum GameMode {
    /// Human vs AI
    HumanVsAI,
    /// Human vs Human
    HumanVsHuman,
    /// AI vs AI (watch two AIs play)
    AIVsAI,
}

/// Tracks game statistics
#[derive(Debug, Clone)]
pub struct GameStats {
    pub x_wins: u32,
    pub o_wins: u32,
    pub ties: u32,
    pub total_games: u32,
}

impl GameStats {
    pub fn new() -> Self {
        GameStats {
            x_wins: 0,
            o_wins: 0,
            ties: 0,
            total_games: 0,
        }
    }

    pub fn record_win(&mut self, winner: Player) {
        match winner {
            Player::X => self.x_wins += 1,
            Player::O => self.o_wins += 1,
        }
        self.total_games += 1;
    }

    pub fn record_tie(&mut self) {
        self.ties += 1;
        self.total_games += 1;
    }

    pub fn print(&self) {
        println!("\n=== Game Statistics ===");
        println!("Total games: {}", self.total_games);
        println!("X wins: {}", self.x_wins);
        println!("O wins: {}", self.o_wins);
        println!("Ties: {}", self.ties);
        println!("=======================\n");
    }
}

impl Default for GameStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Gets a number input from the user within a specified range
fn get_number_input(prompt: &str, min: usize, max: usize) -> usize {
    loop {
        print!("{}", prompt);
        io::stdout().flush().unwrap();

        let mut user_input = String::new();
        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read line");

        match user_input.trim().parse::<usize>() {
            Ok(parsed) if parsed >= min && parsed <= max => return parsed,
            Ok(parsed) => {
                eprintln!("Please enter a number between {} and {}, got {}", min, max, parsed);
            }
            Err(e) => {
                eprintln!("Error while getting input: {}", e);
            }
        }
    }
}

/// Gets yes/no input from the user
fn get_yes_no_input(prompt: &str) -> bool {
    loop {
        print!("{} (y/n): ", prompt);
        io::stdout().flush().unwrap();

        let mut user_input = String::new();
        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read line");

        match user_input.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => eprintln!("Please enter 'y' or 'n'"),
        }
    }
}

/// Displays the main menu and gets the game mode selection
pub fn select_game_mode() -> GameMode {
    println!("\n=== Tic Tac Toe ===");
    println!("Select game mode:");
    println!("1. Human vs AI");
    println!("2. Human vs Human");
    println!("3. AI vs AI");

    let choice = get_number_input("Enter choice (1-3): ", 1, 3);

    match choice {
        1 => GameMode::HumanVsAI,
        2 => GameMode::HumanVsHuman,
        3 => GameMode::AIVsAI,
        _ => unreachable!(),
    }
}

/// Selects the difficulty level for AI
pub fn select_difficulty() -> Difficulty {
    println!("\nSelect AI difficulty:");
    println!("1. Easy (Random moves)");
    println!("2. Medium (Limited depth)");
    println!("3. Hard (Unbeatable)");

    let choice = get_number_input("Enter choice (1-3): ", 1, 3);

    match choice {
        1 => Difficulty::Easy,
        2 => Difficulty::Medium,
        3 => Difficulty::Hard,
        _ => unreachable!(),
    }
}

/// Selects which player goes first
pub fn select_first_player() -> Player {
    println!("\nWho should play first?");
    println!("1. X");
    println!("2. O");

    let choice = get_number_input("Enter choice (1-2): ", 1, 2);

    match choice {
        1 => Player::X,
        2 => Player::O,
        _ => unreachable!(),
    }
}

/// Gets a move from a human player
fn get_human_move() -> usize {
    get_number_input("Enter an index (0-8): ", 0, 8)
}

/// Runs a single game and returns the result (Some(winner) or None for tie)
pub fn run_game(mode: GameMode, difficulty: Difficulty) -> Option<Player> {
    let mut ttt = TicTacToe::new();

    let (ai_x, ai_o) = match mode {
        GameMode::HumanVsAI => {
            let ai_player = select_first_player();
            match ai_player {
                Player::X => (Some(Minimax::new_with_difficulty(Player::X, difficulty)), None),
                Player::O => (None, Some(Minimax::new_with_difficulty(Player::O, difficulty))),
            }
        }
        GameMode::HumanVsHuman => (None, None),
        GameMode::AIVsAI => (
            Some(Minimax::new_with_difficulty(Player::X, difficulty)),
            Some(Minimax::new_with_difficulty(Player::O, difficulty)),
        ),
    };

    ttt.print_board();

    loop {
        let playing = ttt.get_playing();
        println!("{}'s turn to play", playing);

        let input = match (playing, &ai_x, &ai_o) {
            (Player::X, Some(ai), _) => {
                println!("AI is thinking...");
                ai.get_move(&ttt)
            }
            (Player::O, _, Some(ai)) => {
                println!("AI is thinking...");
                ai.get_move(&ttt)
            }
            _ => get_human_move(),
        };

        if let Err(e) = ttt.play_at(input) {
            println!("{}", e);
            continue;
        }

        if let Some(line) = ttt.check_win() {
            ttt.print_board_win(line);
            let winner = ttt.get_other_player();
            println!("Player {} wins!", winner);
            return Some(winner);
        }

        ttt.print_board();

        if !ttt.has_empty_squares() {
            println!("It's a tie!");
            return None;
        }

        // Add a small delay for AI vs AI mode to make it watchable
        if mode == GameMode::AIVsAI {
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }
}

/// Main game loop with menu and statistics
pub fn game_loop() {
    let mut stats = GameStats::new();

    loop {
        let mode = select_game_mode();

        let difficulty = match mode {
            GameMode::HumanVsAI | GameMode::AIVsAI => select_difficulty(),
            GameMode::HumanVsHuman => Difficulty::Hard, // Not used in this mode
        };

        match run_game(mode, difficulty) {
            Some(winner) => stats.record_win(winner),
            None => stats.record_tie(),
        }

        stats.print();

        if !get_yes_no_input("Play again?") {
            println!("\nThanks for playing!");
            stats.print();
            break;
        }
    }
}
