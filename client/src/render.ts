import { player_id, state } from "./game.js";
import { ping, frametime } from "./utils/metrics.js";


// ——— Init ——————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

const canvas = document.getElementById("game") as HTMLCanvasElement;
const dpr = window.devicePixelRatio ?? 1;
canvas.width = window.innerWidth * dpr;
canvas.height = window.innerHeight * dpr;
canvas.style.width = `${window.innerWidth}px`;
canvas.style.height = `${window.innerHeight}px`;

canvas.style.cursor = "crosshair";
const ctx = canvas.getContext("2d")!;
ctx.scale(dpr, dpr);
ctx.font = "14px 'Courier New', Courier, monospace";
ctx.fillStyle = "#000000";

const playerImg = new Image();
playerImg.src = "assets/player.svg";

const boxImg = new Image();
boxImg.src = "assets/box.svg";


// ——— Player ————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

function renderPlayer(x: number, y: number, heading: number) {
    ctx.save();
    ctx.translate(x, y);
    ctx.rotate((-heading + 90) * Math.PI / 180);
    ctx.drawImage(playerImg, -36, -38);
    ctx.restore();
}


const cx = window.innerWidth / 2;
const cy = window.innerHeight / 2;


// ——— Object ————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

function renderObject(objectType: string, x: number, y: number) {
    switch (objectType) {
        case "Box": {
            const hw = boxImg.naturalWidth / 2;
            const hh = boxImg.naturalHeight / 2;
            ctx.drawImage(boxImg, x - hw, y - hh);
        }
    }
}


// ——— Grid ——————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

const GRID = 400;

function renderGrid(originX: number, originY: number): void {
    const w = window.innerWidth;
    const h = window.innerHeight;
    const offsetX = ((originX % GRID) + GRID) % GRID;
    const offsetY = ((originY % GRID) + GRID) % GRID;

    ctx.save();
    ctx.strokeStyle = "rgba(0,0,0,0.12)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let x = -offsetX; x <= w; x += GRID) {
        ctx.moveTo(x, 0);
        ctx.lineTo(x, h);
    }
    for (let y = -offsetY; y <= h; y += GRID) {
        ctx.moveTo(0, y);
        ctx.lineTo(w, y);
    }
    ctx.stroke();
    ctx.restore();
}


// ——— Render ————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

function renderLoop() {
    if (!state) { requestAnimationFrame(renderLoop); return; }

    const player0 = state.players.find((p: any) => p.player_id == player_id);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    renderGrid(player0.x - cx, player0.y - cy);

    //  Players
    for (const player of state.players) {
        if (player0 == player) {
            renderPlayer(cx, cy, player0.heading);
        } else {
            renderPlayer(cx + (player.x - player0.x), cy + (player.y - player0.y), player.heading);
        }
    }

    //  Objects
    for (const object of state.objects) {
        renderObject(object.object_type, cx + (object.x - player0.x), cy + (object.y - player0.y));
    }

    // Metrics
    ctx.fillText(`ping: ${ping.toFixed(2) ?? "--"} ms`, 12, 38);
    ctx.fillText(`fps: ${frametime ? (1000 / frametime).toFixed(2) : "--"}`, 12, 20);

    //  Loop
    requestAnimationFrame(renderLoop);
}

requestAnimationFrame(renderLoop);

