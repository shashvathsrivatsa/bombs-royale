import express from "express";
import { createServer } from "http";
import { WebSocket, WebSocketServer } from "ws";

const app = express();
app.use(express.json());
app.use(express.static("client"));

const server = createServer(app);
const wss = new WebSocketServer({ server })


// ─── Endpoints ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────

app.get("/ping", (_, res) => res.send("pong"));


// ─── Utils ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────

function clamp(x: number, min: number, max: number) {
    return Math.min(Math.max(x, min), max)
}


// ─── Game State ────────────────────────────────────────────────────────────────────────────────────────────────────────────────

let state = {
    players: {} as Record<string, Player>,
}

interface Player {
    x: number,
    y: number,
    vx: number,
    vy: number,
    [key: string]: number,
}

async function streamState(ws: WebSocket) {
    setInterval(() => {
        ws.send(JSON.stringify(state));
    }, 100);
}

function movePlayer(id: string, action: string, key: string) {
    const MOVE_STEP = 10;

    const keyMap = {
        w: { dir: "vy", step:  MOVE_STEP },
        a: { dir: "vx", step: -MOVE_STEP },
        s: { dir: "vy", step: -MOVE_STEP },
        d: { dir: "vx", step:  MOVE_STEP },
    }

    if (!(key in keyMap)) { return; }

    const { dir, step } = keyMap[key as keyof typeof keyMap];

    switch (action) {
        case "keydown":
            state.players[id][dir] = clamp(state.players[id][dir] + step, -MOVE_STEP, MOVE_STEP);
            return;
        case "keyup":
            state.players[id][dir] = clamp(state.players[id][dir] - step, -MOVE_STEP, MOVE_STEP);
            return;
    }
}

function tick() {

}



// ─── WebSocket ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────

wss.on("connection", (ws, req) => {
    const clientIP = req.headers['x-forwarded-for'] || req.socket.remoteAddress;
    console.log(`Client ${clientIP} connected.`);
    ws.send("connected");

    const id = `player${Object.keys(state.players).length + 1}`;
    state.players[id] = { x: 300, y: 300, vx: 0, vy: 0 };

    streamState(ws);

    ws.on("message", (msg) => {
        const parsed = JSON.parse(msg.toString());
        const { type } = parsed;

        if (type == "ping") {
            ws.send(JSON.stringify({ type: "pong" }));
        }

        if (type == "playerinput") {
            const { action, key } = parsed;
            movePlayer(id, action, key);
        }

    });

    ws.on("close", () => {
        console.log(`Client ${clientIP} disconnected.`);
    });
});



// ─── Start ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────────

server.listen(6767, () => console.log("Started on port 6767"));

