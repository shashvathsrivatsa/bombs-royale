import { ping, frametime } from "./metrics.js";


// ——— Render ————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

const canvas = document.getElementById("game") as HTMLCanvasElement;
canvas.width = window.innerWidth;
canvas.height = window.innerHeight;

const ctx = canvas.getContext("2d")!;
ctx.font = "14px 'Courier New', Courier, monospace";
ctx.fillStyle = "#000000";

const playerImg = new Image();
playerImg.src = "assets/player.svg";


function renderPlayer(x: number, y: number, ctx: CanvasRenderingContext2D): void {
    ctx.drawImage(playerImg, x, y, 64, 64);
}

export function render(state: any) {
    ctx.clearRect(0, 0, canvas.width, canvas.height);

    state.players.forEach((player: any) => {
        renderPlayer(player.x, player.y, ctx);
    });

    ctx.fillText(`ping: ${ping.toFixed(2) ?? "--"} ms`, 12, 38);
    ctx.fillText(`fps: ${frametime ? (1000 / frametime).toFixed(2) : "--"}`, 12, 20);
}


