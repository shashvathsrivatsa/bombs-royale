


// ——— Render ————————————————————————————————————————————————————————————————————————————————————————————————————————————————————

const canvas = document.getElementById("game") as HTMLCanvasElement;
canvas.width = window.innerWidth;
canvas.height = window.innerHeight;


const ctx = canvas.getContext("2d")!;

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
}


