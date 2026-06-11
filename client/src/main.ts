import { render } from "./render.js";
import { startLatencyTest, updatePing, updateFrametime } from "./metrics.js";
import { normalizeCoords } from "./utils.js";


// TODO:
//  3. stream pointer & store it with position (each player's direction should be changing)
//  4. move to 64 bit


// ——— Connect ———————————————————————————————————————————————————————————————————————————————————————————————————————————————————

export const ws = new WebSocket(`ws://${window.location.host}/ws`);

startLatencyTest();

ws.onmessage = (event) => {
    const msg = JSON.parse(event.data);

    if (msg.type == "pong") {
        updatePing();
    }

    if (msg.type == "player-init") {
        playerInit(msg["player-id"]);
    }

    if (msg.type == "game-state") {
        updateFrametime();
        render(msg.state)
    }
};

// ——— Gameplay ——————————————————————————————————————————————————————————————————————————————————————————————————————————————————

export let player_id: number;

function playerInit(id: number) {
    player_id = id;
}


// ——— Event Listener ————————————————————————————————————————————————————————————————————————————————————————————————————————————


//  Key events

function sendKeyEvent(e: KeyboardEvent) {
    ws.send(JSON.stringify({
        type: "keyinput",
        action: e.type,
        key: e.key.toLowerCase(),
    }));
}

window.addEventListener("keydown", (e) => {
    if (e.repeat) return;
    sendKeyEvent(e);
});

window.addEventListener("keyup", sendKeyEvent);


//  Mouse events

window.addEventListener("contextmenu", (e) => e.preventDefault());

window.addEventListener("mousemove", (e) => {
    let coords = normalizeCoords(e.clientX, e.clientY);
    ws.send(JSON.stringify({
        type: "mousemove",
        x: coords.x,
        y: coords.y,
    }));
});

