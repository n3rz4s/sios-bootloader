"use strict";

(() => {
    const buttons = document.querySelectorAll(".code-copy");

    const timers = new WeakMap();

    function selectCode(code) {
        const selection = window.getSelection();

        if (!selection) {
            return;
        }

        const range = document.createRange();

        range.selectNodeContents(code);

        selection.removeAllRanges();
        selection.addRange(range);
    }

    function setStatus(button, message, copied) {
        const label = button.querySelector(".code-copy-label");

        if (!label) {
            return;
        }

        const previousTimer = timers.get(button);

        if (previousTimer !== undefined) {
            window.clearTimeout(previousTimer);
        }

        button.classList.toggle("is-copied", copied);

        label.textContent = message;

        const timer = window.setTimeout(() => {
            button.classList.remove("is-copied");

            label.textContent = "Copy";

            timers.delete(button);
        }, 2200);

        timers.set(button, timer);
    }

    async function copyCode(button) {
        const block = button.closest(".code-block");

        if (!block) {
            return;
        }

        const code = block.querySelector("pre code");

        if (!code) {
            return;
        }

        try {
            if (!navigator.clipboard) {
                throw new Error("Clipboard API unavailable");
            }

            await navigator.clipboard.writeText(
                code.textContent
            );

            setStatus(button, "Copied", true);
        } catch {
            selectCode(code);

            setStatus(button, "Ctrl / Cmd + C", false);
        }
    }

    for (const button of buttons) {
        button.hidden = false;

        button.addEventListener("click", () => {
            copyCode(button);
        });
    }
})();