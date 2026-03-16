import http from "http";
import {Server} from "socket.io";

const server = http.createServer()
const io = new Server(server, {
    cors: {
        origin: "http://localhost:5173",
        methods: ["GET", "POST"]
    }
});


let ball_pos = {x: 400, y: 400};
let ball_vel = {x: 5, y: 5};
let ball_can_bounce = true;

let id_to_paddle_y = new Map<string, number>();
let id_to_paddle_x = new Map<string, number>();
let id_to_color = new Map<string, string>();
let scores = new Map<string, number>();

let gameLoopInterval: NodeJS.Timeout | null = null;

function start_game_loop() {
    if (gameLoopInterval) return; // Already running

    gameLoopInterval = setInterval(() => {
        ball_pos.x += ball_vel.x;
        ball_pos.y += ball_vel.y;

        if (ball_pos.x < 0 || ball_pos.x > 800) {
            ball_vel.x *= -1;
        }

        // Check for scoring (ball goes out of bounds on y-axis)
        if (ball_pos.y < 0) {
            // Bottom player scores (top ball went out)
            const bottomPlayer = Array.from(id_to_paddle_y.entries()).find(([_, y]) => y === 750)?.[0];
            if (bottomPlayer) {
                scores.set(bottomPlayer, (scores.get(bottomPlayer) || 0) + 1);
            }
            reset_ball();
        } else if (ball_pos.y > 800) {
            // Top player scores (bottom ball went out)
            const topPlayer = Array.from(id_to_paddle_y.entries()).find(([_, y]) => y === 50)?.[0];
            if (topPlayer) {
                scores.set(topPlayer, (scores.get(topPlayer) || 0) + 1);
            }
            reset_ball();
        }

        io.emit("ball_update", ball_pos);
    }, 16);
}

function stop_game_loop() {
    if (gameLoopInterval) {
        clearInterval(gameLoopInterval);
        gameLoopInterval = null;
    }
}

function check_paddle_collision(paddle_x: number, paddle_y: number) {
    if (ball_pos.x > paddle_x && ball_pos.x < paddle_x + 100 && ball_can_bounce) {
        if (Math.abs(ball_pos.y - paddle_y) < 20) {
            ball_vel.y *= -1;

            ball_can_bounce = false;
            setTimeout(() => {
                ball_can_bounce = true;
            }, 500);
        }
    }
}

function reset_ball() {
    ball_pos = {x: 400, y: 400};
    ball_vel = {x: (Math.random() > 0.5 ? 1 : -1) * 5, y: (Math.random() > 0.5 ? 1 : -1) * 5};
    ball_can_bounce = true;
    io.emit("score_update", Object.fromEntries(scores));
}


io.on("connection", (socket) => {
    console.log(socket.id)

    if (id_to_paddle_y.size >= 2) {
        socket.disconnect();
        return;
    }

    let paddle_y: number;
    let color: string;

    if (id_to_paddle_y.size === 1) {
        paddle_y = 50;
        color = "#00ff00"; // Green for top player
    } else {
        paddle_y = 750;
        color = "#ff00ff"; // Magenta for bottom player
    }

    id_to_paddle_y.set(socket.id, paddle_y);
    id_to_color.set(socket.id, color);
    id_to_paddle_x.set(socket.id, 350);
    scores.set(socket.id, 0);

    socket.emit("paddle_update_y", paddle_y);
    socket.emit("my_color", color);
    socket.emit("paddle_update", 350);
    socket.emit("ball_update", ball_pos);
    socket.emit("score_update", Object.fromEntries(scores));

    // If both players are now connected, start the game
    if (id_to_paddle_y.size === 2) {
        start_game_loop();
        io.emit("game_started", true);
    }

    socket.on("user_update", data => {
        id_to_paddle_x.set(socket.id, data);
        socket.broadcast.emit("paddle_update", data);
        check_paddle_collision(data, id_to_paddle_y.get(socket.id) || 0);
    });

    socket.on("disconnect", () => {
        id_to_paddle_y.delete(socket.id);
        id_to_color.delete(socket.id);
        id_to_paddle_x.delete(socket.id);
        scores.delete(socket.id);

        // Stop game loop if no longer have 2 players
        if (id_to_paddle_y.size < 2) {
            stop_game_loop();
            io.emit("game_stopped", true);
        }
    });
});
server.listen(3000);
