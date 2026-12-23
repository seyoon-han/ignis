// The smallest game with a save: it counts its starts.
localStorage.starts = 1 + Number(localStorage.starts ?? 0);
document.querySelector("#text").textContent = `Start number ${localStorage.starts}`;
