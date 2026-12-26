// page: index.html
settled(() => document.readyState === "complete" && [...document.images].every(i => i.complete));
