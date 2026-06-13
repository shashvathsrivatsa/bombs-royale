import { ws } from "../main.js";


// ——— Metrics ———————————————————————————————————————————————————————————————————————————————————————————————————————————————————
export let ping: number = 0;
export let frametime: number = 0;

//  Start latency test
export function startLatencyTest() {
    ws.onopen = () => {
        setInterval(() => {
            lastPingPoll = performance.now();
            ws.send(JSON.stringify({ type: "ping" }));
        }, 2000);
    };
}


//  Ping
let lastPingPoll = performance.now();

export function updatePing() {
    ping = performance.now() - lastPingPoll;
}

//  Frametime
let lastFrametimePoll = performance.now();

export function updateFrametime() {
    frametime = performance.now() - lastFrametimePoll;
    lastFrametimePoll = performance.now();
}

