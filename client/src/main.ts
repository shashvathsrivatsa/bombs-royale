import { render } from "./render.js";
import { startLatencyTest, updatePing, updateFrametime } from "./metrics.js";


// TODO:
//  2. broadcast instaed of streaming to everything (and see fps improve)
//  3. stream pointer & store it with position (each player's direction should be changing)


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

function sendEvent(e: KeyboardEvent) {
    ws.send(JSON.stringify({
        type: "playerinput",
        action: e.type,
        key: e.key.toLowerCase(),
    }));
}

window.addEventListener("keydown", (e) => {
    if (e.repeat) return;
    sendEvent(e);
});

window.addEventListener("keyup", sendEvent);

