import { player_id } from "./main.js";
import { ping, frametime } from "./metrics.js";


// ——— Render ————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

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


function renderPlayer(x: number, y: number, heading: number): void {
    const hw = playerImg.naturalWidth / 2;
    const hh = playerImg.naturalHeight / 2;
    ctx.save();
    ctx.translate(x + hw, y + hh + 5);
    ctx.rotate((-heading + 90) * Math.PI / 180);
    ctx.drawImage(playerImg, -hw, -hh - 5);
    ctx.restore();
}


let cx: number;
let cy: number;
playerImg.onload = () => {
    cx = (window.innerWidth - playerImg.naturalWidth) / 2;
    cy = (window.innerHeight - playerImg.naturalHeight) / 2;
}


export function render(state: any) {
    const player0 = state.players.find((p: any) => p.player_id == player_id);
    if (!player0 || cx == undefined) return;

    ctx.clearRect(0, 0, canvas.width, canvas.height);

    for (const player of state.players) {
        if (player0 == player) {
            renderPlayer(cx, cy, player0.heading);
        } else {
            renderPlayer(cx + (player.x - player0.x), cy + (player.y - player0.y), player.heading);
        }
    }

    ctx.fillText(`ping: ${ping.toFixed(2) ?? "--"} ms`, 12, 38);
    ctx.fillText(`fps: ${frametime ? (1000 / frametime).toFixed(2) : "--"}`, 12, 20);
}


