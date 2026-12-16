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
                <meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'">
                <title>"Passphrase Lab · Password Generator & Strength Checker"</title>
                <link rel="stylesheet" href="./style.css">
                <script type="module" src="./app.js"></script>
            </head>
            <body>
                <main class="shell">
                    <header class="site-header">
                        <a href="./" class="brand"><span class="brand-icon" aria-hidden="true">"*"</span>"Passphrase Lab"</a>
                        <nav aria-label="Password tools">
                            <a href="#generator-title">"Generate"</a>
                            <a href="#checker-title">"Check strength"</a>
                        </nav>
                    </header>
                    <section class="hero" aria-labelledby="hero-title">
                        <div class="hero-copy">
                            <h1 id="hero-title">"Passwords worth " <em>"remembering."</em></h1>
                            <p>"Generate a passphrase you can remember, or see how strong your password is."</p>
                            <p class="privacy-note" id="privacy"><span aria-hidden="true"></span>"Runs locally in your browser"</p>
                        </div>
                        <div class="hero-art" aria-hidden="true">
                            <div class="orbit orbit-outer"></div>
                            <div class="orbit orbit-inner"></div>
                            <span class="orbit-dot"></span>
                            <span class="orbit-spark">"✦"</span>
                            <div class="lock-body"><span></span></div>
                        </div>
                    </section>
                    <div class="tools">
                        <section class="panel generator" aria-labelledby="generator-title">
                            <div class="panel-heading">
                                <span class="panel-icon sparkle-icon" aria-hidden="true">"✦"</span>
                                <div>
                                    <h2 id="generator-title">"Generate a passphrase"</h2>
                                    <p>"Build a password from familiar, randomly chosen words."</p>
                                </div>
                            </div>
                            <div class="generator-options">
                                <div class="word-option">
                                    <label for="word-count">"Words"</label>
                                    <select id="word-count">
                                        <option value="3">"3"</option>
                                        <option value="4">"4"</option>
                                        <option value="5">"5"</option>
                                        <option value="6" selected="">"6"</option>
                                        <option value="7">"7"</option>
                                        <option value="8">"8"</option>
                                        <option value="9">"9"</option>
                                        <option value="10">"10"</option>
                                        <option value="11">"11"</option>
                                    </select>
                                </div>
                                <label class="symbol-option">
                                    "Use special characters"
                                    <input type="checkbox" id="symbols">
                                </label>
                            </div>
                            <p class="privacy">"Use six or more words for an account password. Special characters replace the underscores between words."</p>
                            <label for="passphrase">"Generated passphrase"</label>
                            <textarea id="passphrase" rows="2" readonly="" spellcheck="false" placeholder="Generate to get a passphrase"></textarea>
                            <div class="generator-actions">
                                <button id="generate" type="button" disabled="">"Generate passphrase"</button>
                                <button id="copy" type="button" disabled="">"Copy"</button>
                                <button id="check" type="button" disabled="">"Check strength"</button>
                            </div>
                            <p class="privacy" id="generator-status" role="status"></p>
                        </section>
                        <section class="panel checker" aria-labelledby="checker-title">
                            <div class="panel-heading">
                                <span class="panel-icon chart-icon" aria-hidden="true"><i></i><i></i><i></i></span>
                                <div>
                                    <h2 id="checker-title">"Check strength"</h2>
                                    <p>"See how well a password holds up against guessing."</p>
                                </div>
                            </div>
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
                            <noscript><p>"Enable JavaScript to run the checker."</p></noscript>
                        </section>
                    </div>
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
