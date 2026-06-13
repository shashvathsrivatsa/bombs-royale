


// ——— Gameplay ——————————————————————————————————————————————————————————————————————————————————————————————————————————————————

export let state: any;
export let player_id: number;

export function playerInit(id: number) {
    player_id = id;
}

export function updateState(s: any) {
    state = s;
}

