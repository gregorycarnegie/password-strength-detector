import { generatePassphrase } from "./passphrase.js";

const byId = (id) => document.getElementById(id);
const password = byId("password");
const toggle = byId("toggle");
const rating = byId("rating");
const meter = byId("meter");
const details = byId("details");
const limit = byId("limit");
const feedback = byId("feedback");
const warning = byId("warning");
const suggestions = byId("suggestions");
const generate = byId("generate");
const copy = byId("copy");
const check = byId("check");
const passphrase = byId("passphrase");
const generatorStatus = byId("generator-status");
const labels = ["Very weak", "Weak", "Fair", "Strong", "Very strong"];
const numberFormat = new Intl.NumberFormat();

function update(assess) {
    const value = password.value;
    details.hidden = true;
    limit.hidden = true;
    delete meter.dataset.level;

    if (!value) {
        rating.textContent = "Waiting for input";
        return;
    }

    try {
        const prefix = value.match(/^.{1,100}/su)[0];
        const result = JSON.parse(assess(prefix));
        rating.textContent = labels[result.score];
        meter.dataset.level = String(result.score + 1);
        byId("guesses").textContent = numberFormat.format(BigInt(result.guesses));
        byId("slow").textContent = result.slow_hash;
        byId("fast").textContent = result.fast_hash;
        warning.textContent = result.warning ?? "";
        warning.hidden = !result.warning;
        suggestions.replaceChildren(...result.suggestions.map((suggestion) => {
            const item = document.createElement("li");
            item.textContent = suggestion;
            return item;
        }));
        suggestions.hidden = !result.suggestions.length;
        feedback.hidden = warning.hidden && suggestions.hidden;
        limit.hidden = prefix.length === value.length;
        details.hidden = false;
    } catch {
        rating.textContent = "Could not assess this password";
    }
}

toggle.addEventListener("click", () => {
    const show = password.type === "password";
    password.type = show ? "text" : "password";
    toggle.textContent = show ? "Hide" : "Show";
});

generate.disabled = false;
generate.addEventListener("click", () => {
    const wordCount = Number(byId("word-count").value);
    passphrase.value = generatePassphrase(wordCount, byId("symbols").checked);
    copy.disabled = false;
    check.disabled = password.disabled;
    generatorStatus.textContent = "Passphrase generated.";
});

copy.addEventListener("click", async () => {
    try {
        await navigator.clipboard.writeText(passphrase.value);
        generatorStatus.textContent = "Copied to clipboard.";
    } catch {
        passphrase.focus();
        passphrase.select();
        generatorStatus.textContent = "Passphrase selected. Use your device’s copy command.";
    }
});

check.addEventListener("click", () => {
    password.value = passphrase.value;
    password.dispatchEvent(new Event("input"));
    password.focus();
});

try {
    const { default: init, assess } = await import("./pkg/password_score.js");
    await init();
    password.disabled = false;
    toggle.disabled = false;
    check.disabled = !passphrase.value;
    password.addEventListener("input", () => update(assess));
    update(assess);
} catch {
    rating.textContent = "Checker failed to load. Reload to retry.";
}
