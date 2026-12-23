"use strict";

(() => {
    const navigation = document.querySelector(".navigation");

    if (!navigation) {
        return;
    }

    const toggle = navigation.querySelector(".navigation-toggle");
    const links = navigation.querySelector(".navigation-links");

    if (!toggle || !links) {
        return;
    }

    const desktop = window.matchMedia("(min-width: 961px)");

    function isOpen() {
        return toggle.getAttribute("aria-expanded") === "true";
    }

    function setOpen(open) {
        navigation.classList.toggle("is-open", open);

        toggle.setAttribute(
            "aria-expanded",
            String(open)
        );

        toggle.setAttribute(
            "aria-label",
            open ? "Close navigation" : "Open navigation"
        );
    }

    function close() {
        if (isOpen()) {
            setOpen(false);
        }
    }

    toggle.addEventListener("click", () => {
        setOpen(!isOpen());
    });

    links.addEventListener("click", (event) => {
        if (event.target.closest("a")) {
            close();
        }
    });

    document.addEventListener("keydown", (event) => {
        if (event.key !== "Escape" || !isOpen()) {
            return;
        }

        close();

        toggle.focus();
    });

    document.addEventListener("click", (event) => {
        if (!isOpen()) {
            return;
        }

        if (!navigation.contains(event.target)) {
            close();
        }
    });

    desktop.addEventListener("change", close);

    navigation.classList.add("navigation-enhanced");

    setOpen(false);
})();