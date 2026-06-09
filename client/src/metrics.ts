import { ws } from "./main.js";


// ——— Metrics ———————————————————————————————————————————————————————————————————————————————————————————————————————————————————

//  Start latency test
ws.onopen = () => {
    lastPingPoll = performance.now();
    ws.send(JSON.stringify({ type: "ping" }));
};

//  Ping
let lastPingPoll = performance.now();
let ping;

export function updatePing() {
    ping = (performance.now() - lastPingPoll).toFixed(2);
    lastPingPoll = performance.now();
    ws.send(JSON.stringify({ type: "ping" }));
}

//  FPS
let lastFrametimePoll = performance.now();
let frametime;

export function updateFrametime() {
    frametime = (performance.now() - lastFrametimePoll).toFixed(2);
    lastFrametimePoll = performance.now();
}

