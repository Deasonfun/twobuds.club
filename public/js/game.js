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
		if (inp) {
			inp.value = '';
			inp.focus();
		}
	};

	window.initTwoBudsGame = function () {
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
		var roundEl = document.getElementById('hud-round');
		var pointsEl = document.getElementById('hud-points');
		var hpEl = document.getElementById('hud-hp');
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
			[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1],
			[1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1],
			[1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1],
			[1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1],
			[1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1],
			[1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1],
			[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
			[1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1],
			[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
		];
		var MAP_H = MAP.length;
		var MAP_W = MAP[0].length;

		var SPAWN_POINTS = [
			{ x: 1.8, y: 1.8 },
			{ x: 14.2, y: 1.8 },
			{ x: 1.8, y: 14.2 },
			{ x: 14.2, y: 14.2 },
			{ x: 8.5, y: 1.8 },
			{ x: 8.5, y: 14.2 },
			{ x: 1.8, y: 8.5 },
			{ x: 14.2, y: 8.5 }
		];

		var player = {
			x: 8.5,
			y: 8.5,
			angle: -Math.PI / 2,
			moveSpeed: 3.4,
			turnSpeed: 2.2,
			bobPhase: 0,
			bobAmount: 0,
			hp: 100,
			maxHp: 100,
			lastHitTime: 0,
			damageFlash: 0,
			points: 500,
			dead: false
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

		var round = 1;
		var toSpawn = 0;
		var spawnTimer = 0;
		var roundPauseTimer = 0;
		var roundBannerTimer = 0;
		var zombies = [];

		var keys = {};
		var pointerLocked = false;
		var hasStarted = false;
		var timers = [];
		var zBuffer = new Float32Array(RENDER_W);

		function later(fn, ms) {
			var id = setTimeout(fn, ms);
			timers.push(id);
			return id;
		}

		cleanupFns.push(function () {
			while (timers.length) clearTimeout(timers.pop());
		});

		// Preload Olympia + Zombie sprites
		var sprites = {};
		[
			'shotgun_1', 'shotgun_2', 'shotgun_3',
			'shotgun_4', 'shotgun_5', 'shotgun_6',
			'shotgun_shoot',
			'zombie_1', 'zombie_2', 'zombie_attack', 'zombie_die', 'zombie_head',
			'zombie_run_1', 'zombie_run_2', 'zombie_run_3', 'zombie_run_4'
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

		function updateHud() {
			if (ammoMagEl) ammoMagEl.textContent = weapon.mag;
			if (ammoResEl) ammoResEl.textContent = weapon.reserve;
			if (ammoDisplayEl) ammoDisplayEl.classList.toggle('low', weapon.mag === 0);
			if (roundEl) roundEl.textContent = 'ROUND ' + round;
			if (pointsEl) pointsEl.textContent = player.points;
			if (hpEl) hpEl.textContent = 'HP ' + Math.max(0, Math.ceil(player.hp));
		}

		function startRound(r) {
			round = r;
			toSpawn = 4 + r * 2;
			spawnTimer = 0.6;
			roundBannerTimer = 2.0;
			// Refill a little reserve ammo each new round so you can keep blasting
			if (r > 1) {
				weapon.reserve = Math.min(38, weapon.reserve + 12);
			}
			updateHud();
		}

		function resetGame() {
			player.x = 8.5;
			player.y = 8.5;
			player.angle = -Math.PI / 2;
			player.hp = 100;
			player.damageFlash = 0;
			player.points = 500;
			player.dead = false;

			weapon.mag = 2;
			weapon.reserve = 38;
			weapon.reloading = false;
			weapon.shooting = false;
			weapon.recoil = 0;
			weapon.flash = 0;
			weapon.frame = 'shotgun_1';

			zombies = [];
			roundPauseTimer = 0;
			startRound(1);
			if (resumeBtn) resumeBtn.textContent = '[ RESUME CARNAGE ]';
			if (pauseTitle) pauseTitle.textContent = 'PAUSED';
		}

		function spawnZombie() {
			// Pick a spawn point farthest from the player with a bit of randomness
			var candidates = SPAWN_POINTS.filter(function (pt) {
				return Math.hypot(pt.x - player.x, pt.y - player.y) > 3.5;
			});
			var pt = candidates.length > 0
				? candidates[Math.floor(Math.random() * candidates.length)]
				: SPAWN_POINTS[Math.floor(Math.random() * SPAWN_POINTS.length)];

			// Round 1: shamblers; Round 2+: increasing chance of BO1 sprinters!
			var sprintChance = round === 1 ? 0.15 : Math.min(0.85, 0.25 + (round - 1) * 0.18);
			var isSprinter = Math.random() < sprintChance;
			var speed = isSprinter
				? (2.15 + Math.min(0.95, round * 0.12) + Math.random() * 0.25)
				: (1.05 + Math.min(0.55, round * 0.08) + Math.random() * 0.2);
			var maxHp = 80 + (round - 1) * 35;

			zombies.push({
				x: pt.x + (Math.random() - 0.5) * 0.6,
				y: pt.y + (Math.random() - 0.5) * 0.6,
				hp: maxHp,
				speed: speed,
				sprinter: isSprinter,
				animPhase: Math.random() * 10,
				attackTimer: 0,
				attackCooldown: 0,
				hitFlash: 0,
				dead: false,
				deathTimer: 0
			});
		}

		function shoot() {
			if (player.dead || weapon.reloading || weapon.shooting) return;
			if (weapon.mag <= 0) {
				reload();
				return;
			}
			weapon.shooting = true;
			weapon.mag--;
			weapon.recoil = 1.0;
			weapon.flash = 1.0;
			weapon.frame = 'shotgun_shoot';
			playSfx('shot');

			// Shotgun blast cone hit detection (hits up to 2 zombies in tight spread)
			var dirX = Math.cos(player.angle);
			var dirY = Math.sin(player.angle);
			var hits = [];
			for (var i = 0; i < zombies.length; i++) {
				var z = zombies[i];
				if (z.dead) continue;
				var vx = z.x - player.x;
				var vy = z.y - player.y;
				var dist = Math.hypot(vx, vy);
				if (dist > 9.5) continue;
				var dot = (vx * dirX + vy * dirY) / Math.max(0.001, dist);
				var angleDiff = Math.acos(Math.max(-1, Math.min(1, dot)));
				// Generous close-range spread, tighter at distance
				var hitCone = Math.atan2(0.46, Math.max(0.6, dist)) + 0.08;
				if (angleDiff <= hitCone) {
					hits.push({ z: z, dist: dist });
				}
			}
			hits.sort(function (a, b) { return a.dist - b.dist; });

			var maxTargets = Math.min(2, hits.length);
			for (var h = 0; h < maxTargets; h++) {
				var target = hits[h].z;
				var d = hits[h].dist;
				var dmg = Math.max(35, Math.round(165 - d * 18));
				target.hp -= dmg;
				target.hitFlash = 0.16;
				player.points += 10;

				// Knockback impulse
				var kx = (target.x - player.x) / Math.max(0.1, d);
				var ky = (target.y - player.y) / Math.max(0.1, d);
				if (!isWall(target.x + kx * 0.25, target.y)) target.x += kx * 0.25;
				if (!isWall(target.x, target.y + ky * 0.25)) target.y += ky * 0.25;

				if (target.hp <= 0) {
					target.dead = true;
					target.deathTimer = 0.65;
					player.points += (d < 2.5 ? 100 : 60);
				}
			}

			updateHud();

			later(function () { weapon.frame = 'shotgun_1'; }, 120);
			later(function () {
				weapon.shooting = false;
				if (weapon.mag === 0 && weapon.reserve > 0 && !player.dead) {
					reload();
				}
			}, 260);
		}

		function reload() {
			if (player.dead || weapon.reloading || weapon.shooting) return;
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
				updateHud();
				weapon.frame = 'shotgun_1';
				weapon.reloading = false;
			}, closeAt + 220);
		}

		function onResumeClick(e) {
			if (e) e.stopPropagation();
			releaseTerminalFocus();
			if (player.dead) {
				resetGame();
			}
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
				if (hasStarted && pauseTitle && !player.dead) pauseTitle.textContent = 'PAUSED';
				startOverlay.classList.remove('hidden');
			} else {
				releaseTerminalFocus();
				startOverlay.classList.add('hidden');
			}
		}

		// The terminal prompt shares the page with the game. While the game
		// owns the mouse, the prompt must not hold focus, or keystrokes land
		// in the input as well as in the game.
		function releaseTerminalFocus() {
			var inp = document.getElementById('cmd-input');
			if (inp) {
				inp.value = '';
				if (document.activeElement === inp) inp.blur();
			}
		}

		function onMouseMove(e) {
			if (!pointerLocked || player.dead) return;
			player.angle += e.movementX * 0.0024;
		}

		function onMouseDown(e) {
			if (e.button !== 0) return;
			if (!startOverlay.classList.contains('hidden')) return;
			shoot();
		}

		function onKeyDown(e) {
			var t = e.target;
			if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA')) return;
			keys[e.code] = true;
			if (e.code === 'KeyR' && startOverlay.classList.contains('hidden')) {
				reload();
			}
		}

		function onKeyUp(e) {
			// Always clear, even if focus has slipped to the prompt: a stuck
			// key would make the player drift forever.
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

		function update(dt, nowSec) {
			if (!startOverlay.classList.contains('hidden') || player.dead) return;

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
				if (!isWall(player.x + dx + Math.sign(dx) * pad, player.y)) player.x += dx;
				if (!isWall(player.x, player.y + dy + Math.sign(dy) * pad)) player.y += dy;
				player.bobPhase += dt * 9.5;
				player.bobAmount = Math.min(1, player.bobAmount + dt * 6);
			} else {
				player.bobAmount = Math.max(0, player.bobAmount - dt * 6);
			}

			if (weapon.recoil > 0) weapon.recoil = Math.max(0, weapon.recoil - dt * 7.5);
			if (weapon.flash > 0) weapon.flash = Math.max(0, weapon.flash - dt * 11.0);
			if (player.damageFlash > 0) player.damageFlash = Math.max(0, player.damageFlash - dt * 2.5);
			if (roundBannerTimer > 0) roundBannerTimer = Math.max(0, roundBannerTimer - dt);

			// Classic BO1 health regeneration after 4s without getting hit
			if (player.hp < player.maxHp && (nowSec - player.lastHitTime) > 4.0) {
				player.hp = Math.min(player.maxHp, player.hp + 28 * dt);
				updateHud();
			}

			// Spawning & wave progression
			var aliveCount = 0;
			for (var i = 0; i < zombies.length; i++) {
				if (!zombies[i].dead) aliveCount++;
			}

			if (toSpawn > 0) {
				spawnTimer -= dt;
				if (spawnTimer <= 0 && aliveCount < 10) {
					spawnZombie();
					toSpawn--;
					spawnTimer = Math.max(0.55, 1.8 - round * 0.14);
				}
			} else if (aliveCount === 0 && zombies.length === 0) {
				if (roundPauseTimer <= 0) {
					roundPauseTimer = 2.2;
				} else {
					roundPauseTimer -= dt;
					if (roundPauseTimer <= 0) {
						startRound(round + 1);
					}
				}
			}

			// Update zombies
			for (var zi = zombies.length - 1; zi >= 0; zi--) {
				var z = zombies[zi];
				if (z.hitFlash > 0) z.hitFlash = Math.max(0, z.hitFlash - dt);

				if (z.dead) {
					z.deathTimer -= dt;
					if (z.deathTimer <= 0) {
						zombies.splice(zi, 1);
					}
					continue;
				}

				var toPx = player.x - z.x;
				var toPy = player.y - z.y;
				var dist = Math.hypot(toPx, toPy);

				if (z.attackCooldown > 0) z.attackCooldown -= dt;
				if (z.attackTimer > 0) z.attackTimer -= dt;

				if (dist > 0.85) {
					var mx = (toPx / dist) * z.speed;
					var my = (toPy / dist) * z.speed;

					// Gentle separation from other zombies
					for (var oj = 0; oj < zombies.length; oj++) {
						if (oj === zi || zombies[oj].dead) continue;
						var sdx = z.x - zombies[oj].x;
						var sdy = z.y - zombies[oj].y;
						var sd = Math.hypot(sdx, sdy);
						if (sd > 0.001 && sd < 0.72) {
							mx += (sdx / sd) * 1.4;
							my += (sdy / sd) * 1.4;
						}
					}

					var nx = z.x + mx * dt;
					var ny = z.y + my * dt;
					if (!isWall(nx, z.y)) z.x = nx;
					if (!isWall(z.x, ny)) z.y = ny;

					z.animPhase += dt * (z.sprinter ? 10.5 : 4.2);
				} else if (z.attackCooldown <= 0) {
					// Claw swipe!
					z.attackTimer = 0.35;
					z.attackCooldown = 0.95;
					player.hp -= 34;
					player.lastHitTime = nowSec;
					player.damageFlash = 1.0;
					updateHud();

					if (player.hp <= 0) {
						player.hp = 0;
						player.dead = true;
						updateHud();
						if (pauseTitle) pauseTitle.textContent = 'GAME OVER // ROUND ' + round;
						if (resumeBtn) resumeBtn.textContent = '[ PLAY AGAIN ]';
						if (document.pointerLockElement && document.exitPointerLock) {
							try { document.exitPointerLock(); } catch (e) {}
						}
						startOverlay.classList.remove('hidden');
					}
				}
			}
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

		function getZombieSprite(z) {
			if (z.dead) return sprites['zombie_die'];
			if (z.attackTimer > 0) return sprites['zombie_attack'];
			if (z.sprinter) {
				var idx = (Math.floor(z.animPhase) % 4) + 1;
				return sprites['zombie_run_' + idx];
			}
			return (Math.floor(z.animPhase) % 2 === 0) ? sprites['zombie_1'] : sprites['zombie_2'];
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
				zBuffer[col] = perpDist;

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

			// Render zombies as Z-buffered billboards sorted farthest-to-nearest
			var order = zombies.map(function (z) {
				var dx = z.x - player.x;
				var dy = z.y - player.y;
				return { z: z, distSq: dx * dx + dy * dy };
			});
			order.sort(function (a, b) { return b.distSq - a.distSq; });

			var invDet = 1.0 / (planeX * dirY - dirX * planeY);
			ctx.imageSmoothingEnabled = false;

			for (var oi = 0; oi < order.length; oi++) {
				var z = order[oi].z;
				var sp = getZombieSprite(z);
				if (!sp || !sp.complete || sp.naturalWidth === 0) continue;

				var sx = z.x - player.x;
				var sy = z.y - player.y;
				var transformX = invDet * (dirY * sx - dirX * sy);
				var transformY = invDet * (-planeY * sx + planeX * sy);
				if (transformY <= 0.18) continue;

				// Stop zombies ballooning when they get right up on the player:
				// size them as if they were at least 0.6 units away.
				var depth = Math.max(transformY, 0.6);

				var screenX = Math.floor((RENDER_W / 2) * (1 + transformX / transformY));
				var spriteH = Math.floor((RENDER_H / depth) * 0.72);
				var spriteW = Math.floor(spriteH * (sp.naturalWidth / sp.naturalHeight));

				// Collapse downward slightly during death frame
				var yDrop = z.dead ? Math.floor((1 - z.deathTimer / 0.65) * spriteH * 0.28) : 0;
				var drawBottom = Math.floor(halfH + (RENDER_H / depth) * 0.5) + yDrop;
				var drawTop = drawBottom - spriteH;
				var drawLeft = Math.floor(screenX - spriteW / 2);

				var startCol = Math.max(0, drawLeft);
				var endCol = Math.min(RENDER_W - 1, drawLeft + spriteW - 1);

				ctx.save();
				if (z.hitFlash > 0) {
					ctx.filter = 'brightness(2.4)';
				} else {
					var zShade = Math.max(0.32, Math.min(1.15, 1.15 - transformY / 11.5 + weapon.flash * 0.45));
					ctx.filter = 'brightness(' + zShade.toFixed(2) + ')';
				}

				for (var stripe = startCol; stripe <= endCol; stripe++) {
					if (transformY < zBuffer[stripe]) {
						var texX = Math.floor(((stripe - drawLeft) * sp.naturalWidth) / spriteW);
						ctx.drawImage(sp, texX, 0, 1, sp.naturalHeight, stripe, drawTop, 1, spriteH);
					}
				}
				ctx.restore();
			}

			// Offscreen zombie indicators: arrow at the screen edge pointing
			// toward any live zombie outside the view (including behind you).
			var sideCount = { left: 0, right: 0 };
			for (var zi = 0; zi < zombies.length; zi++) {
				var oz = zombies[zi];
				if (oz.dead) continue;
				var osx = oz.x - player.x;
				var osy = oz.y - player.y;
				var oTransformY = invDet * (-planeY * osx + planeX * osy);
				var oScreenX = oTransformY > 0.18
					? (RENDER_W / 2) * (1 + (invDet * (dirY * osx - dirX * osy)) / oTransformY)
					: NaN;
				if (oTransformY > 0.18 && oScreenX >= 0 && oScreenX < RENDER_W) continue;
				var rel = Math.atan2(osy, osx) - player.angle;
				while (rel > Math.PI) rel -= Math.PI * 2;
				while (rel < -Math.PI) rel += Math.PI * 2;
				var side = rel >= 0 ? 'right' : 'left';
				var slot = sideCount[side]++;
				var cy = halfH + (slot - 1) * 16;
				ctx.fillStyle = '#ff4040';
				ctx.beginPath();
				if (side === 'right') {
					ctx.moveTo(RENDER_W - 4, cy);
					ctx.lineTo(RENDER_W - 18, cy - 9);
					ctx.lineTo(RENDER_W - 18, cy + 9);
				} else {
					ctx.moveTo(4, cy);
					ctx.lineTo(18, cy - 9);
					ctx.lineTo(18, cy + 9);
				}
				ctx.closePath();
				ctx.fill();
				// Zombie head next to the arrow (arrow at the edge, head inside it)
				var head = sprites['zombie_head'];
				if (head && head.complete && head.naturalWidth > 0) {
					var hx = side === 'right' ? RENDER_W - 43 : 21;
					ctx.drawImage(head, hx, cy - 9, 22, 18);
				}
			}

			// Draw Olympia directly onto the canvas
			var wsp = sprites[weapon.frame];
			if (wsp && wsp.complete && wsp.naturalWidth > 0) {
				var scale = 1.04 * (1 + weapon.recoil * 0.06);
				var drawW = Math.round(wsp.naturalWidth * scale);
				var drawH = Math.round(wsp.naturalHeight * scale);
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
				ctx.drawImage(wsp, -drawW * 0.65, -drawH, drawW, drawH);
				ctx.restore();
			}

			// Damage flash vignette (turns into stark CRT flash when hit)
			if (player.damageFlash > 0) {
				ctx.fillStyle = 'rgba(255, 255, 255, ' + (player.damageFlash * 0.35).toFixed(2) + ')';
				ctx.fillRect(0, 0, RENDER_W, RENDER_H);
			}

			// Round transition banner drawn right onto the CRT buffer
			if (roundBannerTimer > 0) {
				ctx.save();
				ctx.fillStyle = '#ffffff';
				ctx.font = 'bold 20px "Courier New", monospace';
				ctx.textAlign = 'center';
				ctx.fillText('ROUND ' + round, RENDER_W / 2, 46);
				ctx.restore();
			}

			applyTerminalDither();
		}

		startRound(1);
		var last = performance.now();
		function loop(now) {
			var dt = Math.min(0.05, (now - last) / 1000);
			last = now;
			update(dt, now / 1000);
			render();
			rafId = requestAnimationFrame(loop);
		}

		updateHud();
		rafId = requestAnimationFrame(loop);
	};
})();
