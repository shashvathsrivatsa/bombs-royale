import { render } from "./render.js";
import { startLatencyTest, updatePing, updateFrametime } from "./metrics.js";


// ——— Connect ———————————————————————————————————————————————————————————————————————————————————————————————————————————————————

export const ws = new WebSocket(`ws://${window.location.host}/ws`);

startLatencyTest();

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
        key: e.key.toLowerCase(),
    }));
}

window.addEventListener("keydown", (e) => {
    if (e.repeat) return;
    sendEvent(e);
});

window.addEventListener("keyup",   sendEvent);

