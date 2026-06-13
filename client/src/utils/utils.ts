export function normalizeCoords(x: number, y: number) {
    let x_norm = x - window.innerWidth / 2;
    let y_norm = (window.innerHeight / 2 + 5) - y;
    return { x: x_norm, y: y_norm };
}

