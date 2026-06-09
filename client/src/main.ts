import { render } from "./render.js";
import { updatePing, updateFrametime } from "./metrics.js";

//  TODO:
//  1. don't spam ping, poll every X ms
//  2. add requestanimationfrmae
//  3. log metrics on screen?


// ——— Connect ———————————————————————————————————————————————————————————————————————————————————————————————————————————————————

export const ws = new WebSocket(`ws://${window.location.host}/ws`);

ws.onmessage = (event) => {
    const msg = JSON.parse(event.data);

    if (msg.type == "pong") {
        updatePing();
    }

    if (msg.type == "game-state") {
        updateFrametime();
        render(msg.state)
    }
};



// ——— Event Listener ————————————————————————————————————————————————————————————————————————————————————————————————————————————

function sendEvent(e: KeyboardEvent) {
    ws.send(JSON.stringify({
        type: "playerinput",
        action: e.type,
        key: e.key,
    }));
}

window.addEventListener("keydown", (e) => {
    if (e.repeat) return;
    sendEvent(e);
});

window.addEventListener("keyup",   sendEvent);

