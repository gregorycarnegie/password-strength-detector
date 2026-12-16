use std::{env, fs};
use topcoat::{
    context::Cx,
    view::{ViewExt, view},
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), std::io::Error> {
    let output = env::args_os().nth(1).expect("pass the output HTML path");
    let cx = &Cx::new();
    let page = view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <meta name="description" content="Generate memorable passphrases and check password strength on your device.">
                <meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'">
                <title>"Passphrase Lab · Password Generator & Strength Checker"</title>
                <link rel="icon" type="image/svg+xml" href="./favicon.svg">
                <link rel="stylesheet" href="./style.css">
                <script type="module" src="./app.js"></script>
            </head>
            <body>
                <main class="shell">
                    <header>
                        <a class="brand" href="./"><span class="mark" aria-hidden="true">"✳"</span>"Passphrase Lab"</a>
                        <span id="privacy"><i></i>"Runs on your device"</span>
                    </header>
                    <div class="workspace">
                        <nav aria-label="Tools">
                            <a href="#generator-title" id="generator-title" aria-current="page">"Generator"</a>
                            <a href="#checker-title" id="checker-title">"Strength checker"</a>
                        </nav>
                        <section id="generator" aria-labelledby="generator-title">
                            <div class="result">
                                <div class="meta">
                                    <label for="passphrase">"Your passphrase"</label>
                                    <span id="length"></span>
                                </div>
                                <output id="passphrase" aria-live="off"></output>
                                <div class="actions">
                                    <button id="copy" type="button" disabled=""><i aria-hidden="true"></i>"Copy"</button>
                                    <button id="generate" type="button" disabled=""><span aria-hidden="true">"↻"</span>"Regenerate"</button>
                                    <button id="check" type="button" disabled="">"Check strength →"</button>
                                </div>
                                <p id="generator-status" role="status"></p>
                            </div>
                            <div class="settings">
                                <div class="count">
                                    <label for="word-count">"Word count"</label>
                                    <output id="count" for="word-count">"6"</output>
                                </div>
                                <div class="slider">
                                    <span>"3"</span>
                                    <input type="range" min="3" max="11" value="6" id="word-count">
                                    <span>"11"</span>
                                </div>
                                <p id="short" hidden="">"For an account password, use at least six words."</p>
                                <div class="options">
                                    <label><span class="sample">"Aa"</span>"Capitals"<input type="checkbox" id="capitals" checked=""></label>
                                    <label><span class="sample">"09"</span>"Numbers"<input type="checkbox" id="numbers" checked=""></label>
                                    <label><span class="sample">"#!"</span>"Symbols"<input type="checkbox" id="symbols" aria-describedby="hint"></label>
                                </div>
                                <p id="hint">"Words are separated by underscores. Turn on symbols for random separators."</p>
                            </div>
                        </section>
                        <section id="checker" aria-labelledby="checker-title" hidden="">
                            <label for="password">"Password"</label>
                            <div class="field">
                                <input id="password" type="password" autocomplete="off" spellcheck="false" autocapitalize="off" placeholder="Enter a password" aria-describedby="privacy" disabled="">
                                <button id="toggle" type="button" aria-controls="password" disabled="">"Show"</button>
                            </div>
                            <div class="strength">
                            <div class="rating">
                                <span>"Strength"</span>
                                <strong id="rating" role="status">"Loading checker…"</strong>
                            </div>
                            <div class="meter" id="meter" aria-hidden="true">
                                <span></span><span></span><span></span><span></span><span></span>
                            </div>
                            </div>
                            <p id="limit" class="privacy" hidden="">"zxcvbn checks the first 100 characters."</p>
                            <div id="details" hidden="">
                                <dl class="stats">
                                    <div><dt>"Estimated guesses"</dt><dd id="guesses"></dd></div>
                                    <div><dt>"Slow offline hash"</dt><dd id="slow"></dd></div>
                                    <div><dt>"Fast offline hash"</dt><dd id="fast"></dd></div>
                                </dl>
                                <p class="privacy">"Offline estimates assume 10,000 and 10 billion guesses per second, respectively."</p>
                                <div id="feedback" class="feedback" hidden="">
                                    <h3>"How to improve it"</h3>
                                    <p id="warning" hidden=""></p>
                                    <ul id="suggestions" hidden=""></ul>
                                </div>
                            </div>

                        </section>
                    </div>
                    <noscript>"Enable JavaScript to generate and check passwords."</noscript>
                    <footer>
                        "Powered by "
                        <a href="https://github.com/shssoichiro/zxcvbn-rs">"zxcvbn-rs"</a>
                        " and "
                        <a href="https://github.com/tokio-rs/topcoat">"Topcoat"</a>
                        "."
                    </footer>
                </main>
            </body>
        </html>
    };
    fs::write(
        output,
        page.single()
            .await
            .map_err(std::io::Error::other)?
            .render(cx),
    )?;
    Ok(())
}
