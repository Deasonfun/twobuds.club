(function () {
	var rafId = null;
	var cleanupFns = [];

	window.stopTwoBudsGame = function () {
		if (rafId !== null) {
			cancelAnimationFrame(rafId);
			rafId = null;
		}
		while (cleanupFns.length) {
			try { cleanupFns.pop()(); } catch (e) {}
		}
		if (document.pointerLockElement && document.exitPointerLock) {
			try { document.exitPointerLock(); } catch (e) {}
		}
		window.twoBudsGameActive = false;

		var slot = document.getElementById('crt-game-slot');
		if (slot) slot.innerHTML = '';
		var inp = document.getElementById('cmd-input');
		if (inp) inp.focus();
	};

	window.initTwoBudsGame = function () {
		// Clean up any prior instance first
		if (rafId !== null) {
			cancelAnimationFrame(rafId);
			rafId = null;
		}
		while (cleanupFns.length) {
			try { cleanupFns.pop()(); } catch (e) {}
		}

		var canvas = document.getElementById('game-canvas');
		var startOverlay = document.getElementById('start-overlay');
		var resumeBtn = document.getElementById('game-resume-btn');
		var pauseTitle = document.getElementById('pause-title');
		var ammoMagEl = document.getElementById('ammo-mag');
		var ammoResEl = document.getElementById('ammo-res');
		var ammoDisplayEl = document.getElementById('ammo-display');
		if (!canvas || !startOverlay) return;

		var ctx = canvas.getContext('2d', { willReadFrequently: true });
		window.twoBudsGameActive = true;

		var RENDER_W = 480;
		var RENDER_H = 270;
		canvas.width = RENDER_W;
		canvas.height = RENDER_H;

		// 4x4 Bayer ordered-dithering matrix & 4-tone 70s white-phosphor CRT palette
		var BAYER4 = [
			0 / 16,  8 / 16,  2 / 16, 10 / 16,
			12 / 16, 4 / 16, 14 / 16,  6 / 16,
			3 / 16, 11 / 16,  1 / 16,  9 / 16,
			15 / 16, 7 / 16, 13 / 16,  5 / 16
		];
		var PALETTE_R = [8, 68, 158, 238];
		var PALETTE_G = [10, 78, 172, 246];
		var PALETTE_B = [9, 73, 165, 242];

		var MAP = [
			[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
		];
		var MAP_H = MAP.length;
		var MAP_W = MAP[0].length;

		var player = {
			x: 6.0,
			y: 6.0,
			angle: -Math.PI / 2,
			moveSpeed: 3.4,
			turnSpeed: 2.2,
			bobPhase: 0,
			bobAmount: 0
		};

		var weapon = {
			mag: 2,
			maxMag: 2,
			reserve: 38,
			reloading: false,
			shooting: false,
			recoil: 0,
			flash: 0,
			frame: 'shotgun_1'
		};

		var keys = {};
		var pointerLocked = false;
		var timers = [];

		function later(fn, ms) {
			var id = setTimeout(fn, ms);
			timers.push(id);
			return id;
		}

		cleanupFns.push(function () {
			while (timers.length) clearTimeout(timers.pop());
		});

		var sprites = {};
		[
			'shotgun_1', 'shotgun_2', 'shotgun_3',
			'shotgun_4', 'shotgun_5', 'shotgun_6',
			'shotgun_shoot'
		].forEach(function (name) {
			var im = new Image();
			im.src = '/' + name + '.png';
			sprites[name] = im;
		});

		var sfx = {};
		['switch', 'open', 'shell', 'close', 'shot'].forEach(function (name) {
			var a = new Audio('/audio/olympia/' + name + '.wav');
			a.preload = 'auto';
			sfx[name] = a;
		});

		function playSfx(name) {
			var base = sfx[name];
			if (!base) return;
			var clip = base.cloneNode();
			clip.volume = 0.8;
			clip.play().catch(function () {});
		}

		function updateAmmoHud() {
			if (ammoMagEl) ammoMagEl.textContent = weapon.mag;
			if (ammoResEl) ammoResEl.textContent = weapon.reserve;
			if (ammoDisplayEl) ammoDisplayEl.classList.toggle('low', weapon.mag === 0);
		}

		function shoot() {
			if (weapon.reloading || weapon.shooting) return;
			if (weapon.mag <= 0) {
				reload();
				return;
			}
			weapon.shooting = true;
			weapon.mag--;
			weapon.recoil = 1.0;
			weapon.flash = 1.0;
			weapon.frame = 'shotgun_shoot';
			updateAmmoHud();
			playSfx('shot');

			later(function () { weapon.frame = 'shotgun_1'; }, 120);
			later(function () {
				weapon.shooting = false;
				if (weapon.mag === 0 && weapon.reserve > 0) {
					reload();
				}
			}, 260);
		}

		function reload() {
			if (weapon.reloading || weapon.shooting) return;
			if (weapon.mag >= weapon.maxMag || weapon.reserve <= 0) return;

			weapon.reloading = true;
			var needed = Math.min(weapon.maxMag - weapon.mag, weapon.reserve);

			weapon.frame = 'shotgun_2';
			playSfx('open');

			later(function () { weapon.frame = 'shotgun_3'; }, 240);
			later(function () { weapon.frame = 'shotgun_4'; playSfx('shell'); }, 440);

			if (needed >= 2) {
				later(function () { weapon.frame = 'shotgun_5'; playSfx('shell'); }, 740);
			}

			var closeAt = needed >= 2 ? 1040 : 740;
			later(function () { weapon.frame = 'shotgun_6'; playSfx('close'); }, closeAt);

			later(function () {
				weapon.mag += needed;
				weapon.reserve -= needed;
				updateAmmoHud();
				weapon.frame = 'shotgun_1';
				weapon.reloading = false;
			}, closeAt + 220);
		}

		var hasStarted = false;
		function onResumeClick(e) {
			if (e) e.stopPropagation();
			startOverlay.classList.add('hidden');
			if (!hasStarted) {
				hasStarted = true;
				playSfx('switch');
			}
			if (canvas.requestPointerLock) {
				canvas.requestPointerLock();
			}
		}

		function onCanvasClick() {
			if (!pointerLocked && startOverlay.classList.contains('hidden')) {
				if (canvas.requestPointerLock) canvas.requestPointerLock();
			}
		}

		function onPointerLockChange() {
			pointerLocked = (document.pointerLockElement === canvas);
			if (!pointerLocked) {
				if (hasStarted && pauseTitle) pauseTitle.textContent = 'PAUSED';
				startOverlay.classList.remove('hidden');
			} else {
				startOverlay.classList.add('hidden');
			}
		}

		function onMouseMove(e) {
			if (!pointerLocked) return;
			player.angle += e.movementX * 0.0024;
		}

		function onMouseDown(e) {
			if (e.button !== 0) return;
			if (!startOverlay.classList.contains('hidden')) return;
			shoot();
		}

		function onKeyDown(e) {
			keys[e.code] = true;
			if (e.code === 'KeyR' && startOverlay.classList.contains('hidden')) {
				reload();
			}
		}

		function onKeyUp(e) {
			keys[e.code] = false;
		}

		if (resumeBtn) resumeBtn.addEventListener('click', onResumeClick);
		canvas.addEventListener('click', onCanvasClick);
		document.addEventListener('pointerlockchange', onPointerLockChange);
		document.addEventListener('mousemove', onMouseMove);
		document.addEventListener('mousedown', onMouseDown);
		document.addEventListener('keydown', onKeyDown);
		document.addEventListener('keyup', onKeyUp);

		cleanupFns.push(function () {
			if (resumeBtn) resumeBtn.removeEventListener('click', onResumeClick);
			canvas.removeEventListener('click', onCanvasClick);
			document.removeEventListener('pointerlockchange', onPointerLockChange);
			document.removeEventListener('mousemove', onMouseMove);
			document.removeEventListener('mousedown', onMouseDown);
			document.removeEventListener('keydown', onKeyDown);
			document.removeEventListener('keyup', onKeyUp);
		});

		function isWall(x, y) {
			var mx = Math.floor(x);
			var my = Math.floor(y);
			if (my < 0 || my >= MAP_H || mx < 0 || mx >= MAP_W) return true;
			return MAP[my][mx] !== 0;
		}

		function update(dt) {
			if (!startOverlay.classList.contains('hidden')) return;

			if (keys['ArrowLeft']) player.angle -= player.turnSpeed * dt;
			if (keys['ArrowRight']) player.angle += player.turnSpeed * dt;

			var forward = (keys['KeyW'] || keys['ArrowUp'] ? 1 : 0) - (keys['KeyS'] || keys['ArrowDown'] ? 1 : 0);
			var strafe = (keys['KeyD'] ? 1 : 0) - (keys['KeyA'] ? 1 : 0);

			var dx = Math.cos(player.angle) * forward - Math.sin(player.angle) * strafe;
			var dy = Math.sin(player.angle) * forward + Math.cos(player.angle) * strafe;
			var len = Math.hypot(dx, dy);

			if (len > 0) {
				dx = (dx / len) * player.moveSpeed * dt;
				dy = (dy / len) * player.moveSpeed * dt;
				var pad = 0.25;
				if (!isWall(player.x + dx + Math.sign(dx) * pad, player.y)) {
					player.x += dx;
				}
				if (!isWall(player.x, player.y + dy + Math.sign(dy) * pad)) {
					player.y += dy;
				}
				player.bobPhase += dt * 9.5;
				player.bobAmount = Math.min(1, player.bobAmount + dt * 6);
			} else {
				player.bobAmount = Math.max(0, player.bobAmount - dt * 6);
			}

			if (weapon.recoil > 0) weapon.recoil = Math.max(0, weapon.recoil - dt * 7.5);
			if (weapon.flash > 0) weapon.flash = Math.max(0, weapon.flash - dt * 11.0);
		}

		function applyTerminalDither() {
			var imgData = ctx.getImageData(0, 0, RENDER_W, RENDER_H);
			var d = imgData.data;
			for (var y = 0; y < RENDER_H; y++) {
				var by = (y & 3) << 2;
				var rowOff = y * RENDER_W;
				for (var x = 0; x < RENDER_W; x++) {
					var p = (rowOff + x) << 2;
					var lum = (d[p] * 0.299 + d[p + 1] * 0.587 + d[p + 2] * 0.114) / 255.0;
					lum = (lum - 0.5) * 1.2 + 0.5;
					if (lum < 0) lum = 0;
					else if (lum > 1) lum = 1;

					var bayer = BAYER4[by + (x & 3)];
					var idx = Math.floor(lum * 3.0 + (bayer - 0.5) * 0.85 + 0.5);
					if (idx < 0) idx = 0;
					else if (idx > 3) idx = 3;

					d[p] = PALETTE_R[idx];
					d[p + 1] = PALETTE_G[idx];
					d[p + 2] = PALETTE_B[idx];
					d[p + 3] = 255;
				}
			}
			ctx.putImageData(imgData, 0, 0);
		}

		function render() {
			var halfH = RENDER_H / 2;

			var ceilGrad = ctx.createLinearGradient(0, 0, 0, halfH);
			ceilGrad.addColorStop(0, '#101214');
			ceilGrad.addColorStop(1, '#2c3034');
			ctx.fillStyle = ceilGrad;
			ctx.fillRect(0, 0, RENDER_W, halfH);

			var floorGrad = ctx.createLinearGradient(0, halfH, 0, RENDER_H);
			floorGrad.addColorStop(0, '#1c1e20');
			floorGrad.addColorStop(1, '#44484c');
			ctx.fillStyle = floorGrad;
			ctx.fillRect(0, halfH, RENDER_W, halfH);

			var fov = Math.PI / 3;
			var dirX = Math.cos(player.angle);
			var dirY = Math.sin(player.angle);
			var planeLen = Math.tan(fov / 2);
			var planeX = -dirY * planeLen;
			var planeY = dirX * planeLen;
			var flashBoost = weapon.flash * 70;

			for (var col = 0; col < RENDER_W; col++) {
				var camX = (2 * col) / RENDER_W - 1;
				var rayDirX = dirX + planeX * camX;
				var rayDirY = dirY + planeY * camX;

				var mapX = Math.floor(player.x);
				var mapY = Math.floor(player.y);

				var deltaDistX = rayDirX === 0 ? 1e30 : Math.abs(1 / rayDirX);
				var deltaDistY = rayDirY === 0 ? 1e30 : Math.abs(1 / rayDirY);

				var stepX, stepY, sideDistX, sideDistY;
				if (rayDirX < 0) {
					stepX = -1;
					sideDistX = (player.x - mapX) * deltaDistX;
				} else {
					stepX = 1;
					sideDistX = (mapX + 1.0 - player.x) * deltaDistX;
				}
				if (rayDirY < 0) {
					stepY = -1;
					sideDistY = (player.y - mapY) * deltaDistY;
				} else {
					stepY = 1;
					sideDistY = (mapY + 1.0 - player.y) * deltaDistY;
				}

				var hit = false;
				var side = 0;
				var guard = 0;
				while (!hit && guard++ < 64) {
					if (sideDistX < sideDistY) {
						sideDistX += deltaDistX;
						mapX += stepX;
						side = 0;
					} else {
						sideDistY += deltaDistY;
						mapY += stepY;
						side = 1;
					}
					if (mapY < 0 || mapY >= MAP_H || mapX < 0 || mapX >= MAP_W || MAP[mapY][mapX] > 0) {
						hit = true;
					}
				}

				var perpDist = side === 0 ? (sideDistX - deltaDistX) : (sideDistY - deltaDistY);
				if (perpDist < 0.05) perpDist = 0.05;

				var lineH = Math.floor(RENDER_H / perpDist);
				var drawStart = Math.floor(-lineH / 2 + halfH);

				var wallHitX = side === 0 ? (player.y + perpDist * rayDirY) : (player.x + perpDist * rayDirX);
				wallHitX -= Math.floor(wallHitX);
				var isSeam = wallHitX < 0.025 || wallHitX > 0.975;

				var shade = Math.max(0.16, 1.0 - perpDist / 13.5);
				var baseLum = side === 1 ? 155 : 205;
				if (isSeam) baseLum *= 0.7;
				var v = Math.min(255, Math.floor(baseLum * shade + flashBoost * shade));
				ctx.fillStyle = 'rgb(' + v + ',' + v + ',' + v + ')';
				ctx.fillRect(col, drawStart, 1, lineH);
			}

			var sp = sprites[weapon.frame];
			if (sp && sp.complete && sp.naturalWidth > 0) {
				var scale = 1.04 * (1 + weapon.recoil * 0.06);
				var drawW = Math.round(sp.naturalWidth * scale);
				var drawH = Math.round(sp.naturalHeight * scale);
				var bobX = Math.cos(player.bobPhase) * 4.5 * player.bobAmount;
				var bobY = Math.abs(Math.sin(player.bobPhase)) * 5.5 * player.bobAmount;
				var recX = weapon.recoil * 8;
				var recY = weapon.recoil * 14;
				var drawX = Math.round(RENDER_W * 0.56 - drawW / 2 + bobX + recX);
				var drawY = Math.round(RENDER_H - drawH + 10 + bobY + recY);

				ctx.save();
				ctx.imageSmoothingEnabled = false;
				var baseAngle = 5 + weapon.recoil * 7;
				ctx.translate(drawX + drawW * 0.65, drawY + drawH);
				ctx.rotate((baseAngle * Math.PI) / 180);
				ctx.drawImage(sp, -drawW * 0.65, -drawH, drawW, drawH);
				ctx.restore();
			}

			applyTerminalDither();
		}

		var last = performance.now();
		function loop(now) {
			var dt = Math.min(0.05, (now - last) / 1000);
			last = now;
			update(dt);
			render();
			rafId = requestAnimationFrame(loop);
		}

		updateAmmoHud();
		rafId = requestAnimationFrame(loop);
	};
})();
