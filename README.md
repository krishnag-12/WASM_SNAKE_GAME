# 🐍 WebAssembly Snake Game (WASM_SNAKE_GAME)

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![WebAssembly](https://img.shields.io/badge/webassembly-%23654FF0.svg?style=for-the-badge&logo=webassembly&logoColor=white)
![HTML5](https://img.shields.io/badge/html5-%23E34F26.svg?style=for-the-badge&logo=html5&logoColor=white)

A classic Snake game built with **Rust**, compiled to **WebAssembly (Wasm)**, and rendered using the **HTML5 Canvas API**. 

This project demonstrates how to leverage Rust's performance and memory safety within the browser, creating a seamless and fast gaming experience without JavaScript bottlenecks.

## ✨ Features

- **Blazing Fast**: Game logic is written entirely in Rust and compiled to WebAssembly.
- **Zero-Dependency Rendering**: Directly interacts with the HTML5 Canvas API via `web-sys`.
- **Responsive Canvas**: Automatically adjusts to the window size for a full-screen experience.
- **Modern & Clean UI**: A dark-themed, minimalist background that makes the game pop.

## 🛠️ Tech Stack

- **Core Logic**: [Rust](https://www.rust-lang.org/)
- **Browser Execution**: [WebAssembly (Wasm)](https://webassembly.org/)
- **DOM / Canvas Interaction**: [`wasm-bindgen`](https://rustwasm.github.io/wasm-bindgen/) and [`web-sys`](https://rustwasm.github.io/wasm-bindgen/web-sys/index.html)
- **Frontend**: HTML5 & CSS3

## 🚀 Getting Started

Follow these steps to run the game locally on your machine.

### Prerequisites

You'll need the following installed:
- [Rust & Cargo](https://rustup.rs/)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/) (for building the WebAssembly module)
- A local web server (like `python -m http.server`, `live-server`, or `miniserve`)

### Installation & Build

1. **Clone the repository:**
   ```bash
   git clone https://github.com/krishnag-12/WASM_SNAKE_GAME.git
   cd WASM_SNAKE_GAME
   ```

2. **Build the project for the web using `wasm-pack`:**
   ```bash
   wasm-pack build --target web
   ```
   *This command compiles the Rust code into WebAssembly and generates the necessary JavaScript bindings in the `pkg/` directory.*

### Running the Game

Because WebAssembly cannot be loaded via the `file://` protocol due to CORS restrictions, you must serve the files using a local HTTP server.

If you have Python installed:
```bash
python -m http.server 8080
```

Alternatively, using a Node.js server like `live-server`:
```bash
npx live-server
```

Open your browser and navigate to `http://localhost:8080/static/index.html` (or wherever your server hosted it) to play the game!

## 🎮 How to Play

- Use the **Arrow Keys** (Up, Down, Left, Right) to control the snake.
- Eat the food to grow longer and increase your score.
- Don't hit the walls or your own tail!

## 🤝 Contributing

Contributions, issues, and feature requests are welcome! 
Feel free to check [issues page](https://github.com/krishnag-12/WASM_SNAKE_GAME/issues).

## 📝 License

This project is licensed under the MIT License.
