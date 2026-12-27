// SNAKE.EXE -- phosphor-terminal snake game for the TWO BUDS wiki terminal.
// Loaded by views::snake_crt_fragment() (mirrors the Element 115 shooter:
// the fragment drops into #crt-game-slot and calls window.initSnakeGame()).
//
// Controls: ARROWS / WASD to steer, SPACE to pause, R to restart,
//           ESC / Q to quit back to the terminal.

(function () {
	'use strict';

	var COLS = 24;
	var ROWS = 18;
	var CELL = 20; // canvas is 480x360
	var START_INTERVAL = 140; // ms per step
	var MIN_INTERVAL = 70;
	var SPEED_STEP = 4; // ms shaved off per food eaten

	var instance = null; // current running game, if any

	function initSnakeGame() {
		if (instance && instance.destroy) instance.destroy();
		var stage = document.getElementById('crt-snake-stage');
		var canvas = document.getElementById('snake-canvas');
		if (!stage || !canvas) return;

		var ctx = canvas.getContext('2d');
		var hudScore = document.getElementById('snake-hud-score');
		var hudLength = document.getElementById('snake-hud-length');
		var hudBest = document.getElementById('snake-hud-best');
		var startOverlay = document.getElementById('snake-start-overlay');
		var overOverlay = document.getElementById('snake-over-overlay');
		var overScore = document.getElementById('snake-over-score');
		var overBest = document.getElementById('snake-over-best');
		var startBtn = document.getElementById('snake-start-btn');
		var againBtn = document.getElementById('snake-again-btn');
		var quitBtns = stage.querySelectorAll('[data-snake-quit]');

		var state = 'menu'; // menu | playing | paused | over
		var snake = [];
		var dir = { x: 1, y: 0 };
		var pendingDir = null;
		var food = null;
		var score = 0;
		var interval = START_INTERVAL;
		var lastStep = 0;
		var rafId = 0;
		var audioCtx = null;
		var best = 0;
		try {
			best = parseInt(localStorage.getItem('twobuds-snake-best') || '0', 10) || 0;
		} catch (e) { /* private mode etc. */ }

		function reset() {
			snake = [
				{ x: 8, y: 9 },
				{ x: 7, y: 9 },
				{ x: 6, y: 9 }
			];
			dir = { x: 1, y: 0 };
			pendingDir = null;
			score = 0;
			interval = START_INTERVAL;
			placeFood();
			updateHud();
		}

		function placeFood() {
			var free = [];
			for (var y = 0; y < ROWS; y++) {
				for (var x = 0; x < COLS; x++) {
					var onSnake = false;
					for (var i = 0; i < snake.length; i++) {
						if (snake[i].x === x && snake[i].y === y) { onSnake = true; break; }
					}
					if (!onSnake) free.push({ x: x, y: y });
				}
			}
			if (free.length === 0) { food = null; return; } // board full: win
			food = free[Math.floor(Math.random() * free.length)];
		}

		function updateHud() {
			if (hudScore) hudScore.textContent = 'SCORE ' + score;
			if (hudLength) hudLength.textContent = 'LENGTH ' + snake.length;
			if (hudBest) hudBest.textContent = 'BEST ' + best;
		}

		function beep(freq, dur, type, vol, delay) {
			try {
				if (!audioCtx) audioCtx = new (window.AudioContext || window.webkitAudioContext)();
				if (audioCtx.state === 'suspended') audioCtx.resume();
				var t0 = audioCtx.currentTime + (delay || 0);
				var osc = audioCtx.createOscillator();
				var gain = audioCtx.createGain();
				osc.type = type || 'square';
				osc.frequency.setValueAtTime(freq, t0);
				gain.gain.setValueAtTime(vol || 0.04, t0);
				gain.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
				osc.connect(gain);
				gain.connect(audioCtx.destination);
				osc.start(t0);
				osc.stop(t0 + dur);
			} catch (e) { /* audio is decorative */ }
		}

		function draw(now) {
			ctx.fillStyle = '#000';
			ctx.fillRect(0, 0, canvas.width, canvas.height);

			// faint grid
			ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
			ctx.lineWidth = 1;
			ctx.beginPath();
			for (var gx = 1; gx < COLS; gx++) {
				ctx.moveTo(gx * CELL + 0.5, 0);
				ctx.lineTo(gx * CELL + 0.5, ROWS * CELL);
			}
			for (var gy = 1; gy < ROWS; gy++) {
				ctx.moveTo(0, gy * CELL + 0.5);
				ctx.lineTo(COLS * CELL, gy * CELL + 0.5);
			}
			ctx.stroke();

			// frame
			ctx.strokeStyle = '#fff';
			ctx.lineWidth = 2;
			ctx.strokeRect(1, 1, canvas.width - 2, canvas.height - 2);

			// food: white block with black core (pulsing target)
			if (food) {
				var pulse = 0.75 + 0.25 * Math.sin(now / 160);
				var pad = Math.round(3 + 1.5 * pulse);
				ctx.fillStyle = '#fff';
				ctx.fillRect(food.x * CELL + pad, food.y * CELL + pad, CELL - pad * 2, CELL - pad * 2);
				ctx.fillStyle = '#000';
				ctx.fillRect(food.x * CELL + pad + 3, food.y * CELL + pad + 3, CELL - pad * 2 - 6, CELL - pad * 2 - 6);
			}

			// snake: solid white head, body steps down through grays
			for (var i = snake.length - 1; i >= 0; i--) {
				var seg = snake[i];
				if (i === 0) {
					ctx.fillStyle = '#fff';
				} else {
					var shade = Math.max(0.3, 1 - i * 0.045);
					ctx.fillStyle = 'rgba(255, 255, 255, ' + shade.toFixed(2) + ')';
				}
				var inset = i === 0 ? 1 : 2;
				ctx.fillRect(seg.x * CELL + inset, seg.y * CELL + inset, CELL - inset * 2, CELL - inset * 2);
			}
			// eyes on the head, facing travel direction
			if (snake.length > 0) {
				var h = snake[0];
				ctx.fillStyle = '#000';
				var ex = dir.x * 4, ey = dir.y * 4;
				var px = -dir.y * 4, py = dir.x * 4; // perpendicular
				ctx.fillRect(h.x * CELL + 10 + ex + px - 1.5, h.y * CELL + 10 + ey + py - 1.5, 3, 3);
				ctx.fillRect(h.x * CELL + 10 + ex - px - 1.5, h.y * CELL + 10 + ey - py - 1.5, 3, 3);
			}

			if (state === 'paused') {
				ctx.fillStyle = 'rgba(0, 0, 0, 0.6)';
				ctx.fillRect(0, 0, canvas.width, canvas.height);
				ctx.fillStyle = '#fff';
				ctx.font = 'bold 28px monospace';
				ctx.textAlign = 'center';
				ctx.textBaseline = 'middle';
				ctx.fillText('PAUSED', canvas.width / 2, canvas.height / 2);
			}
		}

		function step() {
			if (pendingDir) {
				// never allow a 180-degree reversal
				if (!(pendingDir.x === -dir.x && pendingDir.y === -dir.y)) dir = pendingDir;
				pendingDir = null;
			}
			var head = { x: snake[0].x + dir.x, y: snake[0].y + dir.y };

			if (head.x < 0 || head.x >= COLS || head.y < 0 || head.y >= ROWS) return gameOver();
			for (var i = 0; i < snake.length; i++) {
				if (snake[i].x === head.x && snake[i].y === head.y) return gameOver();
			}

			snake.unshift(head);
			if (food && head.x === food.x && head.y === food.y) {
				score += 10;
				if (score > best) {
					best = score;
					try { localStorage.setItem('twobuds-snake-best', String(best)); } catch (e) { /* ignore */ }
				}
				interval = Math.max(MIN_INTERVAL, interval - SPEED_STEP);
				beep(660, 0.06, 'square', 0.04);
				beep(990, 0.09, 'square', 0.04, 0.06);
				placeFood();
			} else {
				snake.pop();
			}
			updateHud();
			if (!food) { // ate the last free cell -- board conquered
				state = 'over';
				if (overScore) overScore.textContent = 'SCORE ' + score;
				if (overBest) overBest.textContent = 'BEST ' + best;
				if (overOverlay) overOverlay.classList.remove('hidden');
				beep(880, 0.12, 'square', 0.04);
				beep(1320, 0.18, 'square', 0.04, 0.12);
			}
		}

		function loop(now) {
			if (state === 'playing') {
				if (!lastStep) lastStep = now;
				if (now - lastStep >= interval) {
					lastStep = now;
					step();
				}
			} else {
				lastStep = 0;
			}
			draw(now);
			if (state !== 'destroyed') rafId = requestAnimationFrame(loop);
		}

		function start() {
			reset();
			state = 'playing';
			if (startOverlay) startOverlay.classList.add('hidden');
			if (overOverlay) overOverlay.classList.add('hidden');
			lastStep = 0;
			draw(performance.now());
		}

		function pauseToggle() {
			if (state === 'playing') state = 'paused';
			else if (state === 'paused') state = 'playing';
			lastStep = 0;
		}

		function gameOver() {
			state = 'over';
			beep(160, 0.28, 'sawtooth', 0.05);
			if (overScore) overScore.textContent = 'SCORE ' + score;
			if (overBest) overBest.textContent = 'BEST ' + best;
			if (overOverlay) overOverlay.classList.remove('hidden');
		}

		function quit() {
			destroy();
			var slot = document.getElementById('crt-game-slot');
			if (slot) slot.innerHTML = '';
			var inp = document.getElementById('cmd-input');
			if (inp) inp.focus();
		}

		function destroy() {
			if (rafId) cancelAnimationFrame(rafId);
			rafId = 0;
			state = 'destroyed';
			window.removeEventListener('keydown', onKey, true);
			if (startBtn) startBtn.removeEventListener('click', start);
			if (againBtn) againBtn.removeEventListener('click', start);
			for (var i = 0; i < quitBtns.length; i++) {
				quitBtns[i].removeEventListener('click', quit);
			}
			canvas.removeEventListener('click', onCanvasClick);
			if (instance && instance.destroy === destroy) instance = null;
		}

		function onCanvasClick() {
			if (state === 'menu' || state === 'over') start();
			else if (state === 'paused') pauseToggle();
		}

		function onKey(e) {
			var k = e.key;
			var lk = k.toLowerCase();
			var dirKey = null;
			if (k === 'ArrowUp' || lk === 'w') dirKey = { x: 0, y: -1 };
			else if (k === 'ArrowDown' || lk === 's') dirKey = { x: 0, y: 1 };
			else if (k === 'ArrowLeft' || lk === 'a') dirKey = { x: -1, y: 0 };
			else if (k === 'ArrowRight' || lk === 'd') dirKey = { x: 1, y: 0 };

			if (dirKey) {
				e.preventDefault();
				e.stopPropagation();
				if (state === 'menu' || state === 'over') { start(); pendingDir = dirKey; }
				else if (state === 'playing' || state === 'paused') pendingDir = dirKey;
				return;
			}

			if (lk === ' ') {
				e.preventDefault();
				e.stopPropagation();
				if (state === 'menu' || state === 'over') start();
				else pauseToggle();
				return;
			}

			if (lk === 'enter' && (state === 'menu' || state === 'over')) {
				e.preventDefault();
				e.stopPropagation();
				start();
				return;
			}

			if (lk === 'r' && (state === 'playing' || state === 'paused' || state === 'over')) {
				e.preventDefault();
				e.stopPropagation();
				start();
				return;
			}

			if (k === 'Escape' || lk === 'q') {
				if (state !== 'destroyed') {
					e.preventDefault();
					e.stopPropagation();
					quit();
				}
			}
		}

		// wire up
		reset();
		updateHud();
		if (startBtn) startBtn.addEventListener('click', start);
		if (againBtn) againBtn.addEventListener('click', start);
		for (var i = 0; i < quitBtns.length; i++) {
			quitBtns[i].addEventListener('click', quit);
		}
		canvas.addEventListener('click', onCanvasClick);
		window.addEventListener('keydown', onKey, true);

		// keep keystrokes out of the terminal prompt while playing
		var inp = document.getElementById('cmd-input');
		if (inp) inp.blur();

		instance = { destroy: destroy };
		window.startSnakeGame = start;
		window.quitSnakeGame = quit;
		rafId = requestAnimationFrame(loop);
	}

	window.initSnakeGame = initSnakeGame;
})();
