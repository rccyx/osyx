"use strict";

const menu = document.querySelector("#menu");
const splash = document.querySelector("#splash");
const spinner = document.querySelector("#spinner");
const status = document.querySelector("#status");
const menuButton = document.querySelector("#show-menu");
const splashButton = document.querySelector("#show-splash");
const entries = Array.from(menu.querySelectorAll(".entry"));

let selected = 0;
let animation = null;
let started = null;
let currentFrame = -1;

const frames = Array.from({length: 60}, (_, index) => {
    const image = new Image();
    image.src = `../plymouth/spinner-${index}.png`;
    return image;
});

function select(index) {
    selected = (index + entries.length) % entries.length;
    entries.forEach((entry, i) => {
        entry.setAttribute("aria-pressed", String(i === selected));
    });
}

function tick(timestamp) {
    if (started === null) {
        started = timestamp;
    }
    const frame = Math.floor((timestamp - started) / 40) % frames.length;
    const image = frames[frame];

    if (frame !== currentFrame && image.complete && image.naturalWidth) {
        spinner.src = image.src;
        currentFrame = frame;
    }

    animation = requestAnimationFrame(tick);
}

function stopAnimation() {
    if (animation !== null) {
        cancelAnimationFrame(animation);
        animation = null;
    }
    started = null;
    currentFrame = -1;
}

function showScene(name) {
    stopAnimation();

    const loading = name === "splash";
    menu.hidden = loading;
    splash.hidden = !loading;
    menu.classList.toggle("active", !loading);
    splash.classList.toggle("active", loading);
    menuButton.setAttribute("aria-pressed", String(!loading));
    splashButton.setAttribute("aria-pressed", String(loading));

    if (loading) {
        spinner.src = frames[0].src;
        status.textContent = "Plymouth frame playback · Esc to return";
        animation = requestAnimationFrame(tick);
    } else {
        status.textContent = "Preview only. No firmware or power actions are executed.";
    }
}

function activate(index) {
    select(index);
    const entry = entries[index];

    if (entry.dataset.action === "boot") {
        showScene("splash");
        return;
    }

    status.textContent = `${entry.getAttribute("aria-label")} selected. No system action executed.`;
}

entries.forEach((entry, index) => {
    entry.addEventListener("pointerenter", event => {
        if (event.pointerType === "mouse") {
            select(index);
        }
    });
    entry.addEventListener("focus", () => select(index));
    entry.addEventListener("click", () => activate(index));
});

menuButton.addEventListener("click", () => showScene("menu"));
splashButton.addEventListener("click", () => showScene("splash"));

document.addEventListener("keydown", event => {
    if (event.key === "Escape") {
        showScene("menu");
        return;
    }
    if (menu.hidden || event.target.closest("nav")) {
        return;
    }

    if (["ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp"].includes(event.key)) {
        event.preventDefault();
        const forward = event.key === "ArrowRight" || event.key === "ArrowDown";
        select(selected + (forward ? 1 : -1));
        entries[selected].focus({preventScroll: true});
    } else if (event.key === "Enter") {
        event.preventDefault();
        activate(selected);
    }
});
