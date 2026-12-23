"use strict";

(() => {
    const canvas = document.getElementById("hero-background");

    if (!canvas) {
        return;
    }

    const context = canvas.getContext("2d", {
        alpha: true
    });

    if (!context) {
        return;
    }

    const MAX_PIXEL_RATIO = 2;

    const GRID_ROWS = 36;
    const GRID_SPACING = 12;

    const STAR_SEED = 134;
    const STAR_DENSITY = 3200;

    let frame = null;

    function createRandom(seed) {
        let state = seed;

        return function random() {
            state = (state * 16807) % 2147483647;

            return state / 2147483647;
        };
    }

    function drawStars(width, height) {
        const random = createRandom(STAR_SEED);

        const count = Math.floor(
            width * height / STAR_DENSITY
        );

        for (let index = 0; index < count; index++) {
            const x = random() * width;
            const y = random() * height;

            const radius = 0.3 + random() * 0.8;

            const opacity = 0.12 + random() * 0.55;

            context.fillStyle =
                "rgba(199, 174, 255, " + opacity + ")";

            context.beginPath();

            context.arc(
                x,
                y,
                radius,
                0,
                Math.PI * 2
            );

            context.fill();
        }
    }

    function terrainHeight(horizontal, depth) {
        const waveA = Math.sin(
            horizontal * 11 + depth * 3
        ) * 0.037;

        const waveB = Math.cos(
            horizontal * 20 - depth * 5
        ) * 0.020;

        const waveC = Math.sin(
            depth * 9 + horizontal * 7
        ) * 0.022;

        const left = (
            horizontal - 0.03 - depth * 0.15
        ) * 8;

        const right = (
            horizontal - 0.97 + depth * 0.15
        ) * 8;

        const leftPeak = 0.06 * Math.exp(
            -(left * left)
        );

        const rightPeak = 0.12 * Math.exp(
            -(right * right)
        );

        return (
            0.932 +
            depth * depth * 0.18 -
            leftPeak -
            rightPeak -
            waveA -
            waveB +
            waveC
        );
    }

    function drawTerrain(width, height) {
        const columns = Math.max(
            1,
            Math.ceil(width / GRID_SPACING)
        );

        const stride = columns + 1;

        const heights = new Float32Array(
            stride * (GRID_ROWS + 1)
        );

        for (let row = 0; row <= GRID_ROWS; row++) {
            const depth = row / GRID_ROWS;

            for (let column = 0; column <= columns; column++) {
                const horizontal = column / columns;

                heights[row * stride + column] =
                    terrainHeight(horizontal, depth) * height;
            }
        }

        context.lineWidth = 0.75;

        for (let row = 0; row <= GRID_ROWS; row++) {
            const opacity = 0.48 - 0.40 * row / GRID_ROWS;

            context.strokeStyle =
                "rgba(149, 99, 255, " + opacity + ")";

            context.beginPath();

            for (let column = 0; column <= columns; column++) {
                const x = column / columns * width;
                const y = heights[row * stride + column];

                if (column === 0) {
                    context.moveTo(x, y);
                } else {
                    context.lineTo(x, y);
                }
            }

            context.stroke();
        }

        context.strokeStyle = "rgba(146, 99, 255, 0.22)";

        for (let column = 0; column <= columns; column++) {
            const x = column / columns * width;

            context.beginPath();

            for (let row = 0; row <= GRID_ROWS; row++) {
                const y = heights[row * stride + column];

                if (row === 0) {
                    context.moveTo(x, y);
                } else {
                    context.lineTo(x, y);
                }
            }

            context.stroke();
        }
    }

    function render() {
        frame = null;

        const width = canvas.clientWidth;
        const height = canvas.clientHeight;

        if (width === 0 || height === 0) {
            return;
        }

        const ratio = Math.min(
            window.devicePixelRatio || 1,
            MAX_PIXEL_RATIO
        );

        canvas.width = Math.round(width * ratio);
        canvas.height = Math.round(height * ratio);

        context.setTransform(
            ratio,
            0,
            0,
            ratio,
            0,
            0
        );

        context.clearRect(0, 0, width, height);

        drawStars(width, height);
        drawTerrain(width, height);
    }

    function scheduleRender() {
        if (frame !== null) {
            return;
        }

        frame = window.requestAnimationFrame(render);
    }

    if ("ResizeObserver" in window) {
        const observer = new ResizeObserver(scheduleRender);

        observer.observe(canvas);
    } else {
        window.addEventListener("resize", scheduleRender);
    }

    scheduleRender();
})();