const canvas = document.getElementById("game") as HTMLCanvasElement;
canvas.width = window.innerWidth;
canvas.height = window.innerHeight;

const ctx = canvas.getContext("2d")!;

const playerImg = new Image();
playerImg.src = "assets/player.svg";



// ————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

function renderPlayer(x: number, y: number, ctx: CanvasRenderingContext2D): void {
    ctx.drawImage(playerImg, x, y, 64, 64);
}


playerImg.onload = () => {
    renderPlayer(canvas.width / 2 - 32, canvas.height / 2 - 32, ctx);
};



// ——— Connect ———————————————————————————————————————————————————————————————————————————————————————————————————————————————————

const ws = new WebSocket(`ws://${window.location.host}/ws`);

ws.onmessage = (event) => {
    console.log(event.data);

    const msg = JSON.parse(event.data);

    if (msg.type == "pong") {
        console.log(`Ping: ${(performance.now() - s).toFixed(2)}ms`);
    }
};



// ——— Latency Test ——————————————————————————————————————————————————————————————————————————————————————————————————————————————

let s = 0;

ws.onopen = () => {
    s = performance.now();
    ws.send(JSON.stringify({ type: "ping" }));
};



// ——— Listener ——————————————————————————————————————————————————————————————————————————————————————————————————————————————————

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

