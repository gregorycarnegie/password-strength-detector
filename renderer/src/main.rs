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
                <meta name="description" content="Estimate password strength privately with zxcvbn.">
                <meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'">
                <title>"Password Strength Checker"</title>
                <link rel="stylesheet" href="./style.css">
                <script type="module" src="./app.js"></script>
            </head>
            <body>
                <main class="shell">
                    <header>
                        <h1>"How strong is your password?"</h1>
                        <p class="intro">"See how well it holds up against common guessing patterns."</p>
                    </header>
                    <section class="panel" aria-label="Password strength checker">
                        <label for="password">"Password"</label>
                        <div class="field">
                            <input id="password" type="password" autocomplete="off" spellcheck="false" autocapitalize="off" placeholder="Enter a password" aria-describedby="privacy" disabled="">
                            <button id="toggle" type="button" aria-controls="password" disabled="">"Show"</button>
                        </div>
                        <p class="privacy" id="privacy">"Your password is checked on this device. It is never sent or saved."</p>
                        <div class="rating">
                            <span>"Strength"</span>
                            <strong id="rating" role="status">"Loading checker…"</strong>
                        </div>
                        <div class="meter" id="meter" aria-hidden="true">
                            <span></span><span></span><span></span><span></span><span></span>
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
                                <h2>"How to improve it"</h2>
                                <p id="warning" hidden=""></p>
                                <ul id="suggestions" hidden=""></ul>
                            </div>
                        </div>
                        <noscript><p>"Enable JavaScript to run the checker."</p></noscript>
                    </section>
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
