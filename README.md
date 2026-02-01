# Tic Tac Toe in Rust

A feature-rich command-line Tic Tac Toe game with an unbeatable AI powered by the minimax algorithm with alpha-beta pruning.

## Features

- **Multiple Game Modes**:
  - Human vs AI: Challenge the computer
  - Human vs Human: Play with a friend locally
  - AI vs AI: Watch two AIs battle it out

- **AI Difficulty Levels**:
  - Easy: Random moves (good for beginners)
  - Medium: Limited depth search (balanced challenge)
  - Hard: Full minimax with alpha-beta pruning (unbeatable)

- **Interactive Menu System**: Easy-to-use menus for game setup and configuration

- **Game Statistics**: Track your wins, losses, and ties across multiple games

- **Replay Functionality**: Play multiple games in a session with automatic stat tracking

- **Color-Coded Display**: Beautiful ANSI terminal colors for better visualization

- **Winning Line Highlight**: Winning combinations are highlighted in red

## How to run

### Prerequisites
- install git: `sudo apt install git`
- install cargo with rustup: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- install gcc: `sudo apt install gcc`

### Run
```shell
git clone https://github.com/3nabla3/ttt_rust.git
cd ttt_rust
cargo run --release
```

## How to play

1. When you start the game, select a game mode (Human vs AI, Human vs Human, or AI vs AI)
2. If playing against AI, choose the difficulty level
3. Choose who plays first (X or O)
4. Enter numbers 0-8 to place your piece on the board:
   ```
   0 | 1 | 2
   ---------
   3 | 4 | 5
   ---------
   6 | 7 | 8
   ```
5. The game will announce the winner or declare a tie
6. View your statistics and choose to play again or quit

## How this works

This implementation uses the **minimax algorithm with alpha-beta pruning** for the AI player. The algorithm:
- Explores all possible game states recursively
- Evaluates positions using a scoring function
- Uses alpha-beta pruning to eliminate unnecessary branches
- Guarantees optimal play (the Hard difficulty AI cannot be beaten)

The Medium difficulty limits the search depth to provide a more balanced challenge, while Easy mode makes random valid moves.

Checkout the [YouTube video](https://youtu.be/RnTjTinM-vM) I made about this project for more details on the original implementation.

## Running Tests

```shell
cargo test
```

All game logic and AI behavior is thoroughly tested with unit tests.

## Project Structure

- `src/main.rs`: Entry point
- `src/game.rs`: Game loop, menu system, and statistics
- `src/ttt/`: Tic Tac Toe game logic
  - `mod.rs`: Game state and board management
  - `ttt_enums.rs`: Player and piece enums
  - `error.rs`: Custom error types
- `src/minimax/`: AI implementation
  - `mod.rs`: Minimax algorithm with difficulty levels
  - `child_gen.rs`: Game state generation
