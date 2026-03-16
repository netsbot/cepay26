import p5 from "p5";
import {io} from "socket.io-client";

let connected = false;
let gameStarted = false;

const socket = io("ws://localhost:3000");
socket.on("connect", () => {
    connected = true;
});

socket.on("disconnect", () => {
    connected = false;
});

socket.on("game_started", () => {
    gameStarted = true;
});

socket.on("game_stopped", () => {
    gameStarted = false;
});

socket.on("paddle_update", (data) => {
    their_paddle.x = data;
});

socket.on("ball_update", (data) => {
    ball = data;
});

socket.on("paddle_update_y", (data) => {
    if (data === 750) {
        my_paddle.y = 750;
        their_paddle.y = 50;
    } else {
        my_paddle.y = 50;
        their_paddle.y = 750;
    }
});

socket.on("my_color", (data) => {
    my_color = data;
});

socket.on("score_update", (data) => {
    scores = data;
});


let my_paddle = {x: 350, y: 750};
let their_paddle = {x: 350, y: 50};
let ball = {x: 400, y: 400};
let my_color = "#ff00ff";
let scores: Record<string, number> = {};

function draw_paddle(p: p5, x: number, y: number, color: string) {
    p.push();
    p.fill(color);
    p.rect(x, y, 100, 10);
    p.pop();
}

function draw_scores(p: p5) {
    p.push();
    p.fill(255);
    p.textSize(24);
    p.textAlign(p.CENTER);

    // Display scores
    const scoreArray = Object.values(scores);
    if (scoreArray.length >= 2) {
        p.text(`Score: ${scoreArray[0]} - ${scoreArray[1]}`, 400, 30);
    }

    p.pop();
}

const main = (p: p5) => {
    p.setup = () => {
        let canvas = p.createCanvas(800, 800);
        p.background(0);
        canvas.parent("app");
    };

    p.draw = () => {
        if (!connected) {
            p.background(0);
            p.push();
            p.fill(255);
            p.textSize(32);
            p.textAlign(p.CENTER, p.CENTER);
            p.text("Connecting...", 400, 400);
            p.pop();
            return;
        }

        if (!gameStarted) {
            p.background(0);
            p.push();
            p.fill(255);
            p.textSize(32);
            p.textAlign(p.CENTER, p.CENTER);
            p.text("Waiting for opponent...", 400, 400);
            p.pop();
            return;
        }

        p.background(0);
        my_paddle.x = p.constrain(p.mouseX, 0, 800);

        draw_paddle(p, my_paddle.x, my_paddle.y, my_color);

        // Determine opponent's color (opposite of mine)
        const their_color = my_color === "#ff00ff" ? "#00ff00" : "#ff00ff";
        draw_paddle(p, their_paddle.x, their_paddle.y, their_color);

        p.push();
        p.fill(255, 255, 0);
        p.ellipse(ball.x, ball.y, 20, 20);
        p.pop();

        draw_scores(p);

        socket.emit("user_update", my_paddle.x);
    };
};

new p5(main);
