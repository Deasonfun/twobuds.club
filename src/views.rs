fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn index_page() -> String {
    r##"<!DOCTYPE html>
<html>
	<head>
		<meta charset="utf-8"/>
		<title>[TWO BUDS]</title>
		<link rel="icon" type="image/png" href="/favicon.ico">
		<link rel="stylesheet" href="/css/reset.css"/>
		<link rel="stylesheet" href="/css/style.css?v=20"/>
		<script src="/js/htmx.min.js"></script>
	</head>
	<body>
		<div id="theater-backdrop" onclick="if (document.body.classList.contains('theater-mode')) { var b = document.getElementById('theater-toggle-btn'); if (b) b.click(); }"></div>
		<header>
			<center>
				<a href="http://twobuds.club"><img id="header-image" src="/two_buds_squiggle.png" alt="Two Buds"/></a>
			</center>
		</header>
		<center>
			<div id="video-container">
				<div id="player-shell">
					<div
						id="video-wrapper"
						class="static-home-trigger"
						hx-get="/tv/interstitial"
						hx-target="#video-container"
						hx-swap="innerHTML"
						onclick="document.body.classList.add('theater-mode');"
						title="Click to tune in"
					>
						<img
							id="playButton"
							class="play_button static_screen static_blurred"
							src="/tv_static.gif?v=2"
							alt="Click to tune in"
						/>
						<div id="static-play-badge" aria-hidden="true">
							<svg viewBox="0 0 24 24" width="54" height="54" fill="currentColor"><polygon points="7,4 21,12 7,20"/></svg>
						</div>
					</div>
				</div>
			</div>
			<div id="wiki-link-row">
				<button
				id="wiki-terminal-btn"
				type="button"
				hx-get="/wiki/overlay"
				hx-target="#wiki-overlay"
				hx-swap="innerHTML"
				onclick="window.unlockAudio && window.unlockAudio();"
				>[ WIKI TERMINAL ]</button>
			</div>
			__GALLERY__
			<div id="social-links-container">
				<a href="https://www.youtube.com/channel/UCoJRtvFq6wKvv5YCeocfQIw"><img src="/youtube_logo.png?v=2" class="social-links" alt="YouTube"/></a>
				<a href="https://twitter.com/twobuds_?s=20"><img src="/twitter_logo.png?v=2" class="social-links" alt="X"/></a>
				<a href="https://www.instagram.com/twobuds_/"><img src="/instagram_logo.png?v=2" class="social-links" alt="Instagram"/></a>
				<a href="https://discord.com/invite/uU8RWNh"><img src="/discord_logo.png?v=2" class="social-links" alt="Discord"/></a>
				<a href="https://github.com/Deasonfun/twobuds.club"><img src="/github_logo.png?v=2" class="social-links" alt="GitHub"/></a>
			</div>
		</center>
		<img id="the-hand" src="/the_hand.png?v=5" alt="" aria-hidden="true"/>
		<img id="the-shotgun" src="/shotgun_1.png" alt="" aria-hidden="true"/>
		<div id="shotgun-flash" aria-hidden="true"></div>
		<canvas id="shatter-canvas" aria-hidden="true"></canvas>
		<div id="wiki-overlay" aria-hidden="true"></div>
		<script>
			var olympiaSfx = {};
			(function () {
				var urls = [
					'/the_hand_press.png?v=5',
					'/shotgun_1.png',
					'/shotgun_2.png',
					'/shotgun_3.png',
					'/shotgun_4.png',
					'/shotgun_5.png',
					'/shotgun_6.png',
					'/shotgun_shoot.png'
				];
				urls.forEach(function (u) {
					var img = new Image();
					img.src = u;
				});

				['switch', 'open', 'shell', 'close', 'shot'].forEach(function (name) {
					var a = new Audio('/audio/olympia/' + name + '.wav');
					a.preload = 'auto';
					olympiaSfx[name] = a;
				});
				var clickSfx = new Audio('/audio/remote_click.wav');
				clickSfx.preload = 'auto';
				olympiaSfx['remote_click'] = clickSfx;
			})();

			function playOlympiaSfx(name) {
				var base = olympiaSfx[name];
				if (!base) return;
				var clip = base.cloneNode();
				clip.volume = 0.85;
				clip.play().catch(function () {});
			}

			window.unlockAudio = function () {
				// Prime audio on user click so subsequent timed SFX always play cleanly
				Object.keys(olympiaSfx).forEach(function (k) {
					var a = olympiaSfx[k];
					if (!a) return;
					try {
						var prevVol = a.volume;
						a.volume = 0;
						var p = a.play();
						if (p && p.then) {
							p.then(function () { a.pause(); a.currentTime = 0; a.volume = prevVol; }).catch(function () { a.volume = prevVol; });
						} else {
							a.pause(); a.currentTime = 0; a.volume = prevVol;
						}
					} catch (e) {}
				});
			};

			var theHandTimers = [];
			window.flashTheHand = function () {
				if (!document.body.classList.contains('theater-mode')) return;
				var hand = document.getElementById('the-hand');
				if (!hand) return;

				while (theHandTimers.length) {
					clearTimeout(theHandTimers.pop());
				}

				hand.src = '/the_hand.png?v=5';
				hand.classList.remove('active');
				void hand.offsetWidth;
				hand.classList.add('active');

				// Single tight beat at 25% (300ms): recoil dip + IR & power button flash + click sound together
				theHandTimers.push(setTimeout(function () {
					hand.src = '/the_hand_press.png?v=5';
					playOlympiaSfx('remote_click');
				}, 300));
				// 54% (650ms): release and lower back down
				theHandTimers.push(setTimeout(function () {
					hand.src = '/the_hand.png?v=5';
				}, 650));
			};

			function shatterVideo() {
				var video = document.getElementById('main_video');
				var shell = document.getElementById('player-shell');
				var hints = document.getElementById('theater-hints');
				var canvas = document.getElementById('shatter-canvas');
				if (!canvas) return;

				var target = shell || video || document.getElementById('video-container');
				if (!target) return;

				var rect = target.getBoundingClientRect();
				if (rect.width < 10 || rect.height < 10) return;

				if (video) {
					try { video.pause(); } catch (e) {}
				}

				var vw = window.innerWidth;
				var vh = window.innerHeight;
				canvas.width = vw;
				canvas.height = vh;
				canvas.style.display = 'block';
				var ctx = canvas.getContext('2d');

				// Capture current video frame into an offscreen canvas
				var off = document.createElement('canvas');
				off.width = Math.max(1, Math.round(rect.width));
				off.height = Math.max(1, Math.round(rect.height));
				var octx = off.getContext('2d');
				var captured = false;
				if (video && video.readyState >= 2) {
					try {
						octx.drawImage(video, 0, 0, off.width, off.height);
						captured = true;
					} catch (err) {
						captured = false;
					}
				}
				if (!captured) {
					octx.fillStyle = '#181820';
					octx.fillRect(0, 0, off.width, off.height);
				}

				// Hide video & hints immediately on impact
				if (shell) shell.style.visibility = 'hidden';
				if (hints) hints.style.visibility = 'hidden';

				// Slice into 20 x 12 = 240 fractured shards + 60 fiery pixel sparks
				var cols = 20;
				var rows = 12;
				var pw = off.width / cols;
				var ph = off.height / rows;
				var impactX = rect.left + rect.width * 0.46;
				var impactY = rect.top + rect.height * 0.54;
				var shards = [];

				for (var r = 0; r < rows; r++) {
					for (var c = 0; c < cols; c++) {
						var sx = c * pw;
						var sy = r * ph;
						var cx = rect.left + sx + pw / 2;
						var cy = rect.top + sy + ph / 2;
						var dx = cx - impactX;
						var dy = cy - impactY;
						var dist = Math.max(15, Math.sqrt(dx * dx + dy * dy));
						var power = 10 + Math.random() * 18 + (380 / (dist + 50)) * 7;

						// Slight jagged polygon offsets for each shard
						var j1 = (Math.random() - 0.5) * pw * 0.35;
						var j2 = (Math.random() - 0.5) * ph * 0.35;
						shards.push({
							sx: sx,
							sy: sy,
							w: pw,
							h: ph,
							j1: j1,
							j2: j2,
							x: cx,
							y: cy,
							vx: (dx / dist) * power + (Math.random() - 0.5) * 9,
							vy: (dy / dist) * power - 4 - Math.random() * 8,
							rot: 0,
							vrot: (Math.random() - 0.5) * 0.48
						});
					}
				}

				var sparks = [];
				for (var k = 0; k < 60; k++) {
					var ang = Math.random() * Math.PI * 2;
					var spd = 8 + Math.random() * 24;
					sparks.push({
						x: impactX + (Math.random() - 0.5) * 40,
						y: impactY + (Math.random() - 0.5) * 40,
						vx: Math.cos(ang) * spd,
						vy: Math.sin(ang) * spd - 4,
						size: 4 + Math.random() * 6,
						color: Math.random() > 0.4 ? '#ffbe3b' : '#ff5a1f'
					});
				}

				var start = performance.now();
				var duration = 1150;

				function tick(now) {
					var t = (now - start) / duration;
					ctx.clearRect(0, 0, vw, vh);

					var alpha = Math.max(0, 1 - Math.pow(t, 2.2));
					var scale = Math.max(0.35, 1 - t * 0.35);

					for (var i = 0; i < shards.length; i++) {
						var s = shards[i];
						s.x += s.vx;
						s.y += s.vy;
						s.vy += 0.52;
						s.rot += s.vrot;

						ctx.save();
						ctx.globalAlpha = alpha;
						ctx.translate(s.x, s.y);
						ctx.rotate(s.rot);
						ctx.scale(scale, scale);

						var hw = s.w / 2;
						var hh = s.h / 2;
						ctx.beginPath();
						ctx.moveTo(-hw + s.j1, -hh);
						ctx.lineTo(hw, -hh + s.j2);
						ctx.lineTo(hw - s.j1, hh);
						ctx.lineTo(-hw, hh - s.j2);
						ctx.closePath();

						ctx.save();
						ctx.clip();
						ctx.drawImage(off, s.sx, s.sy, s.w, s.h, -hw - 2, -hh - 2, s.w + 4, s.h + 4);
						ctx.restore();

						// Crisp fractured glass highlight edge so dark frames still pop clearly
						ctx.strokeStyle = 'rgba(255, 255, 255, 0.55)';
						ctx.lineWidth = 1.5;
						ctx.stroke();
						ctx.restore();
					}

					var sparkAlpha = Math.max(0, 1 - t * 1.4);
					if (sparkAlpha > 0) {
						for (var j = 0; j < sparks.length; j++) {
							var sp = sparks[j];
							sp.x += sp.vx;
							sp.y += sp.vy;
							sp.vy += 0.4;
							ctx.save();
							ctx.globalAlpha = sparkAlpha;
							ctx.fillStyle = sp.color;
							ctx.fillRect(sp.x - sp.size / 2, sp.y - sp.size / 2, sp.size, sp.size);
							ctx.restore();
						}
					}

					if (t < 1) {
						requestAnimationFrame(tick);
					} else {
						ctx.clearRect(0, 0, vw, vh);
						canvas.style.display = 'none';
					}
				}

				requestAnimationFrame(tick);
			}

			var shotgunBusy = false;
			window.playShotgunExit = function () {
				if (shotgunBusy || !document.body.classList.contains('theater-mode')) return;
				var gun = document.getElementById('the-shotgun');
				var flash = document.getElementById('shotgun-flash');
				if (!gun) return;
				shotgunBusy = true;

				gun.src = '/shotgun_1.png';
				gun.classList.remove('recoil');
				gun.classList.add('visible');
				playOlympiaSfx('switch');

				// BO1 Olympia reload sequence + synced sound effects -> snap shut -> BLAST & shatter!
				setTimeout(function () {
					gun.src = '/shotgun_2.png';
					playOlympiaSfx('open');
				}, 180);
				setTimeout(function () { gun.src = '/shotgun_3.png'; }, 420);
				setTimeout(function () {
					gun.src = '/shotgun_4.png';
					playOlympiaSfx('shell');
				}, 620);
				setTimeout(function () {
					gun.src = '/shotgun_5.png';
					playOlympiaSfx('shell');
				}, 900);
				setTimeout(function () {
					gun.src = '/shotgun_6.png';
					playOlympiaSfx('close');
				}, 1180);
				setTimeout(function () { gun.src = '/shotgun_1.png'; }, 1360);

				// BANG! Muzzle flash + recoil kick + shot.wav + shatter video into 240 flying shards!
				setTimeout(function () {
					gun.src = '/shotgun_shoot.png';
					gun.classList.add('recoil');
					playOlympiaSfx('shot');
					if (flash) {
						flash.classList.remove('active');
						void flash.offsetWidth;
						flash.classList.add('active');
					}
					shatterVideo();
					// Start fading out the dark theater backdrop right on impact so shards pop against the background
					document.body.classList.remove('theater-mode');
				}, 1500);

				// Settle after recoil, then lower shotgun off screen
				setTimeout(function () {
					gun.src = '/shotgun_1.png';
					gun.classList.remove('recoil');
				}, 1680);

				setTimeout(function () {
					gun.classList.remove('visible');
				}, 1950);

				// Fade smoothly back to the normal homescreen play button as shards finish flying off
				setTimeout(function () {
					var videoContainer = document.getElementById('video-container');
					if (videoContainer) {
						videoContainer.style.opacity = '0';
						videoContainer.innerHTML = '<div id="player-shell"><div id="video-wrapper" class="static-home-trigger" hx-get="/tv/interstitial" hx-target="#video-container" hx-swap="innerHTML" onclick="document.body.classList.add(\'theater-mode\');" title="Click to tune in"><img id="playButton" class="play_button static_screen static_blurred" src="/tv_static.gif?v=2" alt="Click to tune in"/><div id="static-play-badge" aria-hidden="true"><svg viewBox="0 0 24 24" width="54" height="54" fill="currentColor"><polygon points="7,4 21,12 7,20"/></svg></div></div></div>';
						htmx.process(videoContainer);
						requestAnimationFrame(function () {
							videoContainer.style.transition = 'opacity 0.65s ease';
							videoContainer.style.opacity = '1';
						});
					}
					setTimeout(function () {
						if (videoContainer) videoContainer.style.transition = '';
						shotgunBusy = false;
					}, 700);
				}, 2250);
			};

			function shatterTerminalOverlay() {
				var bezel = document.querySelector('#wiki-overlay .crt-bezel');
				var canvas = document.getElementById('shatter-canvas');
				if (!bezel || !canvas) return;

				var rect = bezel.getBoundingClientRect();
				var vw = window.innerWidth;
				var vh = window.innerHeight;
				canvas.width = vw;
				canvas.height = vh;
				canvas.style.display = 'block';
				var ctx = canvas.getContext('2d');

				bezel.style.visibility = 'hidden';

				var cols = 20;
				var rows = 12;
				var pw = rect.width / cols;
				var ph = rect.height / rows;
				var impactX = rect.left + rect.width * 0.46;
				var impactY = rect.top + rect.height * 0.54;
				var shards = [];

				for (var r = 0; r < rows; r++) {
					for (var c = 0; c < cols; c++) {
						var cx = rect.left + c * pw + pw / 2;
						var cy = rect.top + r * ph + ph / 2;
						var dx = cx - impactX;
						var dy = cy - impactY;
						var dist = Math.max(15, Math.sqrt(dx * dx + dy * dy));
						var power = 10 + Math.random() * 18 + (380 / (dist + 50)) * 7;
						var isEdge = (r === 0 || r === rows - 1 || c === 0 || c === cols - 1);
						shards.push({
							w: pw,
							h: ph,
							j1: (Math.random() - 0.5) * pw * 0.35,
							j2: (Math.random() - 0.5) * ph * 0.35,
							x: cx,
							y: cy,
							vx: (dx / dist) * power + (Math.random() - 0.5) * 9,
							vy: (dy / dist) * power - 4 - Math.random() * 8,
							rot: 0,
							vrot: (Math.random() - 0.5) * 0.48,
							fill: isEdge ? '#1d201d' : (Math.random() > 0.72 ? '#233026' : '#0c120e'),
							hasText: !isEdge && Math.random() > 0.45
						});
					}
				}

				var sparks = [];
				for (var k = 0; k < 65; k++) {
					var ang = Math.random() * Math.PI * 2;
					var spd = 8 + Math.random() * 24;
					sparks.push({
						x: impactX + (Math.random() - 0.5) * 40,
						y: impactY + (Math.random() - 0.5) * 40,
						vx: Math.cos(ang) * spd,
						vy: Math.sin(ang) * spd - 4,
						size: 4 + Math.random() * 6,
						color: Math.random() > 0.35 ? '#ffbe3b' : '#ff5a1f'
					});
				}

				var start = performance.now();
				var duration = 1050;
				function tick(now) {
					var t = (now - start) / duration;
					ctx.clearRect(0, 0, vw, vh);
					var alpha = Math.max(0, 1 - Math.pow(t, 2.1));
					var scale = Math.max(0.35, 1 - t * 0.35);

					for (var i = 0; i < shards.length; i++) {
						var s = shards[i];
						s.x += s.vx;
						s.y += s.vy;
						s.vy += 0.52;
						s.rot += s.vrot;

						ctx.save();
						ctx.globalAlpha = alpha;
						ctx.translate(s.x, s.y);
						ctx.rotate(s.rot);
						ctx.scale(scale, scale);

						var hw = s.w / 2;
						var hh = s.h / 2;
						ctx.beginPath();
						ctx.moveTo(-hw + s.j1, -hh);
						ctx.lineTo(hw, -hh + s.j2);
						ctx.lineTo(hw - s.j1, hh);
						ctx.lineTo(-hw, hh - s.j2);
						ctx.closePath();

						ctx.fillStyle = s.fill;
						ctx.fill();
						if (s.hasText) {
							ctx.fillStyle = 'rgba(238, 245, 241, 0.72)';
							ctx.fillRect(-hw * 0.6, -2, s.w * 0.55, 3);
							ctx.fillRect(-hw * 0.6, 5, s.w * 0.35, 2);
						}
						ctx.strokeStyle = 'rgba(240, 248, 244, 0.65)';
						ctx.lineWidth = 1.5;
						ctx.stroke();
						ctx.restore();
					}

					var sparkAlpha = Math.max(0, 1 - t * 1.4);
					if (sparkAlpha > 0) {
						for (var j = 0; j < sparks.length; j++) {
							var sp = sparks[j];
							sp.x += sp.vx;
							sp.y += sp.vy;
							sp.vy += 0.4;
							ctx.save();
							ctx.globalAlpha = sparkAlpha;
							ctx.fillStyle = sp.color;
							ctx.fillRect(sp.x - sp.size / 2, sp.y - sp.size / 2, sp.size, sp.size);
							ctx.restore();
						}
					}

					if (t < 1) {
						requestAnimationFrame(tick);
					} else {
						ctx.clearRect(0, 0, vw, vh);
						canvas.style.display = 'none';
					}
				}
				requestAnimationFrame(tick);
			}

			window.playShotgunExitWikiOverlay = function () {
				var overlay = document.getElementById('wiki-overlay');
				if (shotgunBusy || !overlay || !overlay.classList.contains('open')) return;
				var gun = document.getElementById('the-shotgun');
				var flash = document.getElementById('shotgun-flash');
				if (!gun) return;
				shotgunBusy = true;

				var cmdInp = document.getElementById('cmd-input');
				if (cmdInp) cmdInp.blur();

				gun.src = '/shotgun_1.png';
				gun.classList.remove('recoil');
				gun.classList.add('visible');
				playOlympiaSfx('switch');

				setTimeout(function () { gun.src = '/shotgun_2.png'; playOlympiaSfx('open'); }, 180);
				setTimeout(function () { gun.src = '/shotgun_3.png'; }, 420);
				setTimeout(function () { gun.src = '/shotgun_4.png'; playOlympiaSfx('shell'); }, 620);
				setTimeout(function () { gun.src = '/shotgun_5.png'; playOlympiaSfx('shell'); }, 900);
				setTimeout(function () { gun.src = '/shotgun_6.png'; playOlympiaSfx('close'); }, 1180);
				setTimeout(function () { gun.src = '/shotgun_1.png'; }, 1360);

				setTimeout(function () {
					gun.src = '/shotgun_shoot.png';
					gun.classList.add('recoil');
					playOlympiaSfx('shot');
					if (flash) {
						flash.classList.remove('active');
						void flash.offsetWidth;
						flash.classList.add('active');
					}
					shatterTerminalOverlay();
					overlay.classList.remove('open');
				}, 1500);

				setTimeout(function () {
					gun.src = '/shotgun_1.png';
					gun.classList.remove('recoil');
				}, 1680);

				setTimeout(function () {
					gun.classList.remove('visible');
				}, 1950);

				setTimeout(function () {
					overlay.innerHTML = '';
					shotgunBusy = false;
				}, 2250);
			};

			document.addEventListener('keydown', function (e) {
				if (window.twoBudsGameActive) return;
				var overlay = document.getElementById('wiki-overlay');
				if (overlay && overlay.classList.contains('open')) {
					if (e.key === 'Escape') {
						e.preventDefault();
						window.playShotgunExitWikiOverlay();
					}
					return;
				}
				if (!document.body.classList.contains('theater-mode')) return;
				var tag = e.target && e.target.tagName;
				if (tag === 'INPUT' || tag === 'TEXTAREA') return;

				if (e.key === 'Escape') {
					e.preventDefault();
					window.playShotgunExit();
				} else if (e.code === 'Space') {
					var video = document.getElementById('main_video');
					if (video) {
						e.preventDefault();
						window.flashTheHand();
						if (video.paused) { video.play(); } else { video.pause(); }
					}
				} else if (e.key === 'ArrowRight') {
					e.preventDefault();
					window.flashTheHand();
					htmx.ajax('GET', '/tv/next?theater=true', {
						target: '#video-container',
						swap: 'innerHTML'
					});
				}
			});
		</script>
	</body>
</html>
"##.to_string()
        .replace("__GALLERY__", &gallery_section_html())
}

pub fn interstitial_fragment() -> String {
    r##"<div id="player-shell">
	<div id="video-wrapper">
		<img
			src="/tv_static.gif?v=2"
			class="interstitial static_screen"
			alt="Static"
			hx-get="/tv/next"
			hx-vals='js:{theater: document.body.classList.contains("theater-mode")}'
			hx-trigger="load delay:750ms"
			hx-target="#video-container"
			hx-swap="innerHTML"
		/>
	</div>
</div>"##
        .to_string()
}

pub fn theater_toggle_button(active: bool) -> String {
    let next_active = !active;
    let label = if active { "Exit Theater" } else { "Theater" };
    let title = if active {
        "Exit theater mode (Esc)"
    } else {
        "Enter theater mode"
    };
    let active_class = if active { " active" } else { "" };

    format!(
        r##"<button
	id="theater-toggle-btn"
	type="button"
	class="ctrl-btn{active_class}"
	title="{title}"
	hx-get="/tv/theater/toggle?active={next_active}"
	hx-swap="outerHTML"
	onclick="document.body.classList.toggle('theater-mode', {next_active});"
><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="5" width="20" height="14" rx="2"/></svg><span>{label}</span></button>"##
    )
}

pub fn clip_fragment(clip_url: &str, duration_secs: u32, theater: bool) -> String {
    let escaped_url = escape_html(clip_url);
    let theater_btn = theater_toggle_button(theater);
    format!(
        r##"<div id="player-shell">
	<div id="video-wrapper">
		<video
			id="main_video"
			class="screen"
			src="{escaped_url}"
			autoplay
			playsinline
			hx-get="/tv/interstitial"
			hx-trigger="ended, clip-timeout"
			hx-target="#video-container"
			hx-swap="innerHTML"
			onloadedmetadata="if (this.duration && isFinite(this.duration)) {{ this.currentTime = Math.floor(Math.random() * (Math.floor(this.duration) + 1)); }}"
		></video>
		<div
			id="video-click-overlay"
			hx-get="/tv/next"
			hx-vals='js:{{theater: document.body.classList.contains("theater-mode")}}'
			hx-target="#video-container"
			hx-swap="innerHTML"
			onclick="window.flashTheHand();"
			title="Click for next video"
		></div>
	</div>
</div>
<div id="theater-btn-row">
	{theater_btn}
</div>
<div id="theater-hints">
	<span><kbd>Space</kbd> Play / Pause</span>
	<span><kbd>→</kbd> Next</span>
	<span><kbd>Esc</kbd> Exit Theater</span>
</div>
<script>
	(function () {{
		var video = document.getElementById('main_video');
		if (!video) return;

		var elapsed = 0;
		var limit = {duration_secs};
		function checkTime() {{
			if (!document.body.contains(video)) return;
			if (elapsed >= limit) {{
				htmx.trigger(video, 'clip-timeout');
				return;
			}}
			if (!video.paused) {{
				elapsed++;
			}}
			setTimeout(checkTime, 2000);
		}}
		setTimeout(checkTime, 2000);
	}})();
</script>"##
    )
}

pub fn empty_clips_fragment() -> String {
    r##"<p style="font-family: 'SugarpunchDEMO', sans-serif; padding: 2em;">No clips found.</p>"##
        .to_string()
}

pub fn cubetime_page() -> String {
    r##"<!DOCTYPE html>
<html>
	<head>
		<meta charset="utf-8"/>
		<title>[TWO BUDS] - CUBETIME</title>
		<link rel="stylesheet" href="/css/style.css?v=20"/>
		<script src="/js/htmx.min.js"></script>
		<style>
			body,
			html {
				display: block;
				overflow: hidden;
				margin: 0;
				padding: 0;
				width: 100%;
				height: 100%;
				background: #000;
			}
			#background-img {
				position: fixed;
				top: 0;
				left: 0;
				width: 100%;
				height: 100%;
				object-fit: cover;
				z-index: 0;
				opacity: 100%;
				transition: opacity 2s ease-in-out, width 2s ease-in-out;
			}
			#background-img.fade {
				opacity: 0;
				width: 80%;
			}
			#cube_vid {
				position: fixed;
				top: 0;
				left: 0;
				width: 100%;
				height: 100%;
				object-fit: cover;
				z-index: 1;
				opacity: 0;
				transition: opacity 2s ease-in-out;
			}
			#cube_vid.fade {
				opacity: 1;
			}
			#logo-button {
				position: fixed;
				z-index: 2;
				width: 90%;
				height: auto;
				object-fit: cover;
				overflow: hidden;
				top: 50%;
				left: 50%;
				transform: translate(-50%, -50%);
				transition: opacity 2s ease-in-out, width 2s ease-in-out;
			}
			#logo-button.fade {
				opacity: 0;
				width: 80%;
			}
			#logo-button:hover {
				filter: invert(1);
			}
		</style>
	</head>
	<body>
		<img id="background-img" src="/cubetime/reborn_hallway.png" alt=""/>
		<img
			id="logo-button"
			src="/cubetime/tb_logo.png"
			alt="Enter Cubetime"
			hx-get="/cubetime/play"
			hx-target="#cubetime-media"
			hx-swap="innerHTML"
			hx-trigger="click once"
			hx-on::after-request="document.getElementById('logo-button').classList.add('fade'); document.getElementById('background-img').classList.add('fade');"
		/>
		<div id="cubetime-media"></div>
	</body>
</html>
"##
    .to_string()
}

pub fn cubetime_media_fragment() -> String {
    r##"<video id="cube_vid" loop autoplay playsinline width="300">
	<source src="/cubetime/cube.mp4" type="video/mp4">
</video>
<audio id="cube_mus" loop autoplay>
	<source src="/cubetime/cube_mus.mp3" type="audio/mp3">
</audio>
<audio id="cube_button" autoplay>
	<source src="/cubetime/cube-button-sound.mp3" type="audio/mp3">
</audio>
<script>
	(function () {
		var vid = document.getElementById('cube_vid');
		var mus = document.getElementById('cube_mus');
		var btn = document.getElementById('cube_button');
		if (vid) {
			vid.play().catch(function () {});
			requestAnimationFrame(function () {
				vid.classList.add('fade');
			});
		}
		if (mus) mus.play().catch(function () {});
		if (btn) btn.play().catch(function () {});
	})();
</script>"##
        .to_string()
}

pub fn wiki_page(sid: &str) -> String {
    let escaped_sid = escape_html(sid);
    r##"<!DOCTYPE html>
<html lang="en">
	<head>
		<meta charset="utf-8"/>
		<meta name="viewport" content="width=device-width, initial-scale=1"/>
		<title>CIA DATA SYSTEM // TWO BUDS WIKI</title>
		<link rel="icon" type="image/png" href="/favicon.ico">
		<script src="/js/htmx.min.js"></script>
		<style>
			* {
				box-sizing: border-box;
			}
			html, body {
				margin: 0;
				padding: 0;
				width: 100%;
				height: 100%;
				overflow: hidden;
				background: #040505;
				color: #edf2ef;
				font-family: "Courier New", "Lucida Console", ui-monospace, monospace;
			}
			/* Dark interrogation-room CRT monitor frame */
			.crt-room {
				width: 100vw;
				height: 100vh;
				display: flex;
				align-items: center;
				justify-content: center;
				padding: clamp(10px, 2.2vw, 28px);
				background: #000;
			}
			.crt-bezel {
				position: relative;
				width: min(1160px, 100%);
				height: min(760px, 100%);
				background: #000;
				border: 2px solid #fff;
				border-radius: 0;
				padding: clamp(14px, 2vw, 26px);
				box-shadow: 12px 12px 0 #fff;
				display: flex;
				flex-direction: column;
			}
			.crt-screen {
				position: relative;
				flex: 1;
				min-height: 0;
				background: #000;
				border-radius: 0;
				border: 2px solid #fff;
				box-shadow: none;
				overflow: hidden;
				display: flex;
				flex-direction: column;
			}
			/* CRT phosphor scanlines + glass vignette */
			.crt-screen::before {
				content: "";
				position: absolute;
				inset: 0;
				background: repeating-linear-gradient(
					to bottom,
					rgba(255, 255, 255, 0) 0px,
					rgba(255, 255, 255, 0) 2px,
					rgba(255, 255, 255, 0.06) 3px,
					rgba(255, 255, 255, 0.06) 4px
				);
				pointer-events: none;
				z-index: 4;
			}
			.crt-topbar {
				display: flex;
				justify-content: space-between;
				align-items: center;
				padding: 10px 18px;
				border-bottom: 2px solid #fff;
				font-size: 13px;
				letter-spacing: 0.12em;
				text-transform: uppercase;
				color: #fff;
				background: #000;
				z-index: 2;
			}
			.crt-topbar a {
				color: #fff;
				text-decoration: none;
				border: 1px solid #fff;
				padding: 3px 10px;
				font-size: 12px;
				letter-spacing: 0.1em;
			}
			.crt-topbar a:hover {
				background: #fff;
				color: #000;
			}
			.term-link {
				color: #fff;
				text-decoration: none;
			}
			.term-link:hover {
				color: #ffffff;
				text-decoration: underline;
			}
			.term-scroll {
				position: relative;
				flex: 1;
				min-height: 0;
				overflow-y: auto;
				padding: 18px 22px 10px;
				z-index: 2;
				animation: crt-flicker 7s infinite;
			}
			.term-scroll::-webkit-scrollbar {
				width: 8px;
			}
			.term-scroll::-webkit-scrollbar-track {
				background: rgba(0, 0, 0, 0.35);
			}
			.term-scroll::-webkit-scrollbar-thumb {
				background: #fff;
			}
			.term-boot,
			.term-out,
			.term-doc,
			.term-err {
				margin: 6px 0 14px;
				white-space: pre-wrap;
				word-wrap: break-word;
				font-family: inherit;
				font-size: 15px;
				line-height: 1.48;
			}
			.term-boot {
				color: #fff;
				border-bottom: 1px dashed #fff;
				padding-bottom: 12px;
				margin-bottom: 14px;
			}
			.term-cmd {
				margin-top: 10px;
				font-size: 15px;
				font-weight: 700;
				color: #ffffff;
			}
			.term-prompt-echo {
				color: #fff;
			}
			.term-doc {
				color: #fff;
				background: #000;
				border-left: 2px solid #fff;
				padding: 12px 14px;
			}
			.term-doc-text {
				margin: 0;
				white-space: pre-wrap;
				word-wrap: break-word;
				font-family: inherit;
				font-size: 15px;
				line-height: 1.48;
			}
			.term-img-box {
				margin: 4px 0 16px;
				display: inline-block;
				padding: 8px 10px 10px;
				border: 1px solid #fff;
				background: #000;
			}
			.term-img-hdr {
				font-size: 12px;
				letter-spacing: 0.1em;
				color: #fff;
				margin-bottom: 8px;
			}
			.term-crt-img {
				display: block;
				width: 224px;
				height: auto;
				image-rendering: pixelated;
				border: 1px solid #fff;
				box-shadow: none;
				animation: crt-scan-print 0.9s steps(28, end) forwards;
			}
			@keyframes crt-scan-print {
				0% {
					clip-path: inset(0 0 100% 0);
				}
				100% {
					clip-path: inset(0 0 0 0);
				}
			}
			.term-err {
				color: #000;
				background: #fff;
				padding: 2px 6px;
			}
			.term-input-form {
				display: flex;
				align-items: center;
				gap: 10px;
				padding: 12px 22px 16px;
				border-top: 2px solid #fff;
				background: #000;
				z-index: 3;
			}
			#prompt-path {
				font-size: 16px;
				font-weight: 700;
				white-space: nowrap;
				color: #fff;
			}
			#cmd-input {
				flex: 1;
				background: transparent;
				border: none;
				outline: none;
				color: #fff;
				caret-color: #fff;
				font-family: inherit;
				font-size: 16px;
				font-weight: 700;
				letter-spacing: 0.04em;
			}
			#cmd-input::placeholder {
				color: rgba(255, 255, 255, 0.5);
			}
			.crt-led-bar {
				display: flex;
				justify-content: space-between;
				align-items: center;
				padding: 8px 10px 0;
				font-size: 11px;
				letter-spacing: 0.16em;
				color: #fff;
				user-select: none;
			}
			.crt-led {
				display: inline-block;
				width: 9px;
				height: 9px;
				border-radius: 0;
				background: #fff;
				box-shadow: none;
				margin-right: 6px;
				vertical-align: middle;
			}
			@keyframes crt-flicker {
				0%, 100% { opacity: 1; }
				97% { opacity: 1; }
				98% { opacity: 0.94; }
				99% { opacity: 1; }
			}
			/* Olympia shotgun exit on Esc */
			#the-shotgun {
				position: fixed;
				bottom: 0;
				left: 52%;
				height: min(56vh, 500px);
				width: auto;
				pointer-events: none;
				z-index: 110;
				image-rendering: pixelated;
				transform: translate(-50%, 115%);
				transition: transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
				will-change: transform;
				filter: drop-shadow(0 12px 28px rgba(0, 0, 0, 0.8));
			}
			#the-shotgun.visible {
				transform: translate(-50%, 2%);
			}
			#the-shotgun.visible.recoil {
				transform: translate(-44%, 14%) rotate(7deg) scale(1.06);
				transition: transform 0.06s ease-out;
			}
			#shotgun-flash {
				position: fixed;
				inset: 0;
				pointer-events: none;
				z-index: 105;
				background: radial-gradient(circle at 46% 62%, rgba(255, 210, 100, 0.6), rgba(255, 110, 20, 0.22) 45%, transparent 75%);
				opacity: 0;
			}
			#shotgun-flash.active {
				animation: shotgun-flash-pop 0.24s ease-out forwards;
			}
			@keyframes shotgun-flash-pop {
				0% { opacity: 1; }
				100% { opacity: 0; }
			}
			#shatter-canvas {
				position: fixed;
				inset: 0;
				width: 100vw;
				height: 100vh;
				pointer-events: none;
				z-index: 102;
				display: none;
			}
			#crt-game-slot:empty { display: none; }
			#crt-game-slot {
				position: absolute;
				inset: 0;
				z-index: 3;
				background: #080a09;
			}
			#crt-game-stage {
				position: relative;
				width: 100%;
				height: 100%;
				overflow: hidden;
				background: #080a09;
				user-select: none;
			}
			#crt-game-stage #game-canvas {
				display: block;
				width: 100%;
				height: 100%;
				image-rendering: pixelated;
			}
			#crt-game-stage #crosshair {
				position: absolute;
				top: 50%;
				left: 50%;
				width: 16px;
				height: 16px;
				transform: translate(-50%, -50%);
				pointer-events: none;
				z-index: 6;
			}
			#crt-game-stage #crosshair::before,
			#crt-game-stage #crosshair::after {
				content: "";
				position: absolute;
				background: rgba(238, 246, 242, 0.85);
				box-shadow: 0 0 4px rgba(0, 0, 0, 0.9);
			}
			#crt-game-stage #crosshair::before { top: 7px; left: 0; width: 16px; height: 2px; }
			#crt-game-stage #crosshair::after { left: 7px; top: 0; width: 2px; height: 16px; }
			#crt-game-stage #hud-top-left { position: absolute; top: 12px; left: 14px; z-index: 12; }
			#crt-game-stage #game-exit-btn {
				display: inline-block;
				color: #46ff7a;
				text-decoration: none;
				font-family: inherit;
				font-size: 12px;
				letter-spacing: 0.12em;
				padding: 4px 10px;
				border: 1px solid rgba(70, 255, 122, 0.5);
				background: rgba(6, 10, 8, 0.78);
				text-shadow: 0 0 8px rgba(70, 255, 122, 0.6);
				cursor: pointer;
			}
			#crt-game-stage #game-exit-btn:hover { background: rgba(70, 255, 122, 0.2); color: #c8ffd6; }
			#crt-game-stage #hud-bottom-left {
				position: absolute;
				left: 18px;
				bottom: 14px;
				z-index: 10;
				text-align: left;
				text-shadow: 0 0 8px rgba(238, 246, 242, 0.45), 0 2px 5px rgba(0, 0, 0, 0.9);
			}
			#crt-game-stage #hud-round { font-size: 22px; font-weight: 700; letter-spacing: 0.12em; color: #eef6f2; }
			#crt-game-stage #hud-points { font-size: 14px; letter-spacing: 0.1em; color: rgba(238, 246, 242, 0.85); margin-top: 2px; }
			#crt-game-stage #hud-hp { font-size: 13px; letter-spacing: 0.12em; color: rgba(238, 246, 242, 0.78); margin-top: 2px; }
			#crt-game-stage #hud-bottom-right {
				position: absolute;
				right: 18px;
				bottom: 14px;
				z-index: 10;
				text-align: right;
				text-shadow: 0 0 8px rgba(238, 246, 242, 0.45), 0 2px 5px rgba(0, 0, 0, 0.9);
			}
			#crt-game-stage #weapon-name { font-size: 12px; letter-spacing: 0.18em; color: rgba(238, 246, 242, 0.75); margin-bottom: 2px; }
			#crt-game-stage #ammo-display { font-size: 28px; font-weight: 700; letter-spacing: 0.06em; color: #eef6f2; }
			#crt-game-stage #ammo-display.low { color: #9eaca5; }
			#crt-game-stage #start-overlay {
				position: absolute;
				inset: 0;
				z-index: 11;
				display: flex;
				flex-direction: column;
				align-items: center;
				justify-content: center;
				gap: 12px;
				background: rgba(6, 8, 7, 0.8);
				cursor: pointer;
				text-align: center;
				color: #eef6f2;
			}
			#crt-game-stage #start-overlay.hidden { display: none; }
			#crt-game-stage #start-overlay h1 { margin: 0; font-size: 28px; letter-spacing: 0.18em; text-shadow: 0 0 12px rgba(238, 246, 242, 0.55); }
			#crt-game-stage #start-overlay p { margin: 0; font-size: 14px; letter-spacing: 0.1em; }
			#crt-game-stage #start-overlay .controls-hint { font-size: 12px; color: rgba(238, 246, 242, 0.65); }
			#crt-game-stage .pause-menu-btns { display: flex; gap: 14px; margin-top: 6px; }
			#crt-game-stage .pause-btn {
				font-family: inherit;
				font-size: 14px;
				font-weight: 700;
				letter-spacing: 0.14em;
				padding: 9px 18px;
				border: 2px solid rgba(238, 246, 242, 0.78);
				background: rgba(12, 16, 14, 0.88);
				color: #eef6f2;
				text-decoration: none;
				text-shadow: 0 0 8px rgba(238, 246, 242, 0.45);
				cursor: pointer;
				transition: background 0.15s ease, color 0.15s ease, border-color 0.15s ease;
			}
			#crt-game-stage .pause-btn:hover {
				background: #eef6f2;
				color: #080a09;
				text-shadow: none;
			}
			#crt-game-stage .pause-btn.quit-btn {
				border-color: rgba(255, 107, 107, 0.72);
				color: #ff8a8a;
			}
			#crt-game-stage .pause-btn.quit-btn:hover {
				background: #ff6b6b;
				border-color: #ff6b6b;
				color: #080a09;
			}
		</style>
	</head>
	<body>
		<div class="crt-room">
			<div class="crt-bezel">
				<div class="crt-screen" onclick="var i = document.getElementById('cmd-input'); if (i && window.getSelection().toString() === '') i.focus();">
					<div class="crt-topbar">
						<span>CIA DATA SYSTEM // TWO BUDS ARCHIVE</span>
						<a href="/">[ DISCONNECT ]</a>
					</div>
					<div id="term-scroll" class="term-scroll">
						<pre class="term-boot">CENTRAL INTELLIGENCE AGENCY // TERMINAL 04-B
TWO BUDS INTELLIGENCE ARCHIVE v1.968 -- ACCESS GRANTED
------------------------------------------------------------
COMMANDS:
  DIR              LIST FOLDERS AND ARTICLES
  CD &lt;FOLDER&gt;      ENTER FOLDER (CD .. TO GO BACK)
  OPEN &lt;FILE&gt;      OPEN AN ARTICLE (.TXT OPTIONAL)
  HELP             SHOW ALL COMMANDS
  CLS              CLEAR SCREEN
  EXIT             RETURN TO TWO BUDS TV
  TAB              AUTOCOMPLETE COMMANDS, FOLDERS &amp; FILES</pre>
						<div id="terminal-output"></div>
					</div>
					<form
						id="term-form"
						class="term-input-form"
						hx-post="/wiki/exec"
						hx-target="#terminal-output"
						hx-swap="beforeend"
						hx-on::after-request="var inp = document.getElementById('cmd-input'); if (inp) { inp.value = ''; inp.focus(); } var sc = document.getElementById('term-scroll'); if (sc) sc.scrollTop = sc.scrollHeight;"
					>
						<span id="prompt-path">C:\WIKI&gt;</span>
						<input id="cwd-input" type="hidden" name="cwd" value=""/>
						<input id="sid-input" type="hidden" name="sid" value="__SID__"/>
						<input
							id="cmd-input"
							name="cmd"
							type="text"
							autocomplete="off"
							autocorrect="off"
							autocapitalize="off"
							spellcheck="false"
							autofocus
							placeholder="TYPE DIR, CD, OPEN, OR HELP..."
						/>
					</form>
					<div id="crt-game-slot"></div>
				</div>
				<div class="crt-led-bar">
					<span><span class="crt-led"></span>PWR // PHOSPHOR CRT-68</span>
					<span>TWO BUDS ARCHIVE // CLEARANCE: TOP SECRET</span>
				</div>
			</div>
		</div>
		<img id="the-shotgun" src="/shotgun_1.png" alt="" aria-hidden="true"/>
		<div id="shotgun-flash" aria-hidden="true"></div>
		<canvas id="shatter-canvas" aria-hidden="true"></canvas>
		<script>
			window.scrollTerm = function () {
				var sc = document.getElementById('term-scroll');
				if (sc) sc.scrollTop = sc.scrollHeight;
				var inp = document.getElementById('cmd-input');
				if (inp) inp.focus();
			};

			(function () {
				var inp = document.getElementById('cmd-input');
				var form = document.getElementById('term-form');
				var history = [];
				var histIdx = -1;
				var tabMatches = [];
				var tabIdx = 0;
				var tabBaseCmd = '';

				var COMMANDS = ['DIR', 'CD', 'OPEN', 'HELP', 'CLS', 'CLEAR', 'WHOAMI', 'SNAKE', 'EXIT'];

				function resetTab() {
					tabMatches = [];
					tabIdx = 0;
					tabBaseCmd = '';
				}

				form.addEventListener('submit', function () {
					var val = inp.value.trim();
					if (val) {
						history.push(val);
						histIdx = history.length;
					}
					resetTab();
				});

				inp.addEventListener('input', resetTab);

				inp.addEventListener('keydown', function (e) {
					if (e.key === 'Tab') {
						e.preventDefault();
						var val = inp.value;

						// Cycle through cached matches on repeated Tab presses
						if (tabMatches.length > 1) {
							tabIdx = (tabIdx + 1) % tabMatches.length;
							inp.value = tabBaseCmd + tabMatches[tabIdx];
							return;
						}

						var spaceIdx = val.indexOf(' ');
						if (spaceIdx === -1) {
							var pfx = val.trim().toUpperCase();
							var hits = COMMANDS.filter(function (c) { return c.indexOf(pfx) === 0; });
							if (hits.length === 1) {
								inp.value = hits[0] + (hits[0] === 'CD' || hits[0] === 'OPEN' ? ' ' : '');
							} else if (hits.length > 1) {
								tabMatches = hits;
								tabIdx = 0;
								tabBaseCmd = '';
								inp.value = hits[0];
							}
							return;
						}

						var cmd = val.slice(0, spaceIdx).trim().toUpperCase();
						var arg = val.slice(spaceIdx + 1).trim();
						var cwdEl = document.getElementById('cwd-input');
						var cwd = cwdEl ? cwdEl.value : '';

						fetch('/wiki/complete?cwd=' + encodeURIComponent(cwd) + '&cmd=' + encodeURIComponent(cmd) + '&prefix=' + encodeURIComponent(arg))
							.then(function (r) { return r.json(); })
							.then(function (list) {
								if (!list || list.length === 0) return;
								tabBaseCmd = cmd + ' ';
								if (list.length === 1) {
									inp.value = tabBaseCmd + list[0];
								} else {
									tabMatches = list;
									tabIdx = 0;
									inp.value = tabBaseCmd + list[0];
								}
							})
							.catch(function () {});
						return;
					}

					if (e.key === 'ArrowUp') {
						if (history.length > 0 && histIdx > 0) {
							e.preventDefault();
							histIdx--;
							inp.value = history[histIdx];
							resetTab();
						}
					} else if (e.key === 'ArrowDown') {
						if (histIdx < history.length - 1) {
							e.preventDefault();
							histIdx++;
							inp.value = history[histIdx];
							resetTab();
						} else {
							histIdx = history.length;
							inp.value = '';
							resetTab();
						}
					}
				});

				window.addEventListener('load', function () {
					if (inp) inp.focus();
				});

				// Preload Olympia sprites & decode WAV SFX via Web Audio API (immune to setTimeout autoplay blocks)
				var AudioCtx = window.AudioContext || window.webkitAudioContext;
				var audioCtx = AudioCtx ? new AudioCtx() : null;
				var olympiaBuffers = {};
				var olympiaFallback = {};
				[
					'/shotgun_1.png', '/shotgun_2.png', '/shotgun_3.png',
					'/shotgun_4.png', '/shotgun_5.png', '/shotgun_6.png',
					'/shotgun_shoot.png'
				].forEach(function (u) {
					var im = new Image();
					im.src = u;
				});
				['switch', 'open', 'shell', 'close', 'shot'].forEach(function (name) {
					var url = '/audio/olympia/' + name + '.wav';
					var a = new Audio(url);
					a.preload = 'auto';
					olympiaFallback[name] = a;
					if (audioCtx) {
						fetch(url)
							.then(function (r) { return r.arrayBuffer(); })
							.then(function (buf) { return audioCtx.decodeAudioData(buf); })
							.then(function (decoded) { olympiaBuffers[name] = decoded; })
							.catch(function () {});
					}
				});

				function playSfx(name, delaySec) {
					if (audioCtx && olympiaBuffers[name]) {
						if (audioCtx.state === 'suspended') {
							audioCtx.resume().catch(function () {});
						}
						var src = audioCtx.createBufferSource();
						var gain = audioCtx.createGain();
						src.buffer = olympiaBuffers[name];
						gain.gain.value = 0.85;
						src.connect(gain);
						gain.connect(audioCtx.destination);
						src.start(audioCtx.currentTime + (delaySec || 0));
						return;
					}
					var base = olympiaFallback[name];
					if (!base) return;
					var run = function () {
						var clip = base.cloneNode();
						clip.volume = 0.85;
						clip.play().catch(function () {});
					};
					if (delaySec && delaySec > 0) {
						setTimeout(run, delaySec * 1000);
					} else {
						run();
					}
				}

				function shatterTerminal() {
					var bezel = document.querySelector('.crt-bezel');
					var canvas = document.getElementById('shatter-canvas');
					if (!bezel || !canvas) return;
					var rect = bezel.getBoundingClientRect();
					var vw = window.innerWidth;
					var vh = window.innerHeight;
					canvas.width = vw;
					canvas.height = vh;
					canvas.style.display = 'block';
					var ctx = canvas.getContext('2d');

					// Hide the CRT monitor as it shatters
					bezel.style.visibility = 'hidden';

					var cols = 20;
					var rows = 12;
					var pw = rect.width / cols;
					var ph = rect.height / rows;
					var impactX = rect.left + rect.width * 0.46;
					var impactY = rect.top + rect.height * 0.54;
					var shards = [];

					for (var r = 0; r < rows; r++) {
						for (var c = 0; c < cols; c++) {
							var cx = rect.left + c * pw + pw / 2;
							var cy = rect.top + r * ph + ph / 2;
							var dx = cx - impactX;
							var dy = cy - impactY;
							var dist = Math.max(15, Math.sqrt(dx * dx + dy * dy));
							var power = 10 + Math.random() * 18 + (380 / (dist + 50)) * 7;
							var isEdge = (r === 0 || r === rows - 1 || c === 0 || c === cols - 1);
							shards.push({
								w: pw,
								h: ph,
								j1: (Math.random() - 0.5) * pw * 0.35,
								j2: (Math.random() - 0.5) * ph * 0.35,
								x: cx,
								y: cy,
								vx: (dx / dist) * power + (Math.random() - 0.5) * 9,
								vy: (dy / dist) * power - 4 - Math.random() * 8,
								rot: 0,
								vrot: (Math.random() - 0.5) * 0.48,
								fill: isEdge ? '#1d201d' : (Math.random() > 0.72 ? '#233026' : '#0c120e'),
								hasText: !isEdge && Math.random() > 0.45
							});
						}
					}

					var sparks = [];
					for (var k = 0; k < 65; k++) {
						var ang = Math.random() * Math.PI * 2;
						var spd = 8 + Math.random() * 24;
						sparks.push({
							x: impactX + (Math.random() - 0.5) * 40,
							y: impactY + (Math.random() - 0.5) * 40,
							vx: Math.cos(ang) * spd,
							vy: Math.sin(ang) * spd - 4,
							size: 4 + Math.random() * 6,
							color: Math.random() > 0.35 ? '#ffbe3b' : '#ff5a1f'
						});
					}

					var start = performance.now();
					var duration = 1050;
					function tick(now) {
						var t = (now - start) / duration;
						ctx.clearRect(0, 0, vw, vh);
						var alpha = Math.max(0, 1 - Math.pow(t, 2.1));
						var scale = Math.max(0.35, 1 - t * 0.35);

						for (var i = 0; i < shards.length; i++) {
							var s = shards[i];
							s.x += s.vx;
							s.y += s.vy;
							s.vy += 0.52;
							s.rot += s.vrot;

							ctx.save();
							ctx.globalAlpha = alpha;
							ctx.translate(s.x, s.y);
							ctx.rotate(s.rot);
							ctx.scale(scale, scale);

							var hw = s.w / 2;
							var hh = s.h / 2;
							ctx.beginPath();
							ctx.moveTo(-hw + s.j1, -hh);
							ctx.lineTo(hw, -hh + s.j2);
							ctx.lineTo(hw - s.j1, hh);
							ctx.lineTo(-hw, hh - s.j2);
							ctx.closePath();

							ctx.fillStyle = s.fill;
							ctx.fill();
							if (s.hasText) {
								ctx.fillStyle = 'rgba(238, 245, 241, 0.72)';
								ctx.fillRect(-hw * 0.6, -2, s.w * 0.55, 3);
								ctx.fillRect(-hw * 0.6, 5, s.w * 0.35, 2);
							}
							ctx.strokeStyle = 'rgba(240, 248, 244, 0.65)';
							ctx.lineWidth = 1.5;
							ctx.stroke();
							ctx.restore();
						}

						var sparkAlpha = Math.max(0, 1 - t * 1.4);
						if (sparkAlpha > 0) {
							for (var j = 0; j < sparks.length; j++) {
								var sp = sparks[j];
								sp.x += sp.vx;
								sp.y += sp.vy;
								sp.vy += 0.4;
								ctx.save();
								ctx.globalAlpha = sparkAlpha;
								ctx.fillStyle = sp.color;
								ctx.fillRect(sp.x - sp.size / 2, sp.y - sp.size / 2, sp.size, sp.size);
								ctx.restore();
							}
						}

						if (t < 1) {
							requestAnimationFrame(tick);
						} else {
							ctx.clearRect(0, 0, vw, vh);
						}
					}
					requestAnimationFrame(tick);
				}

				var shotgunBusy = false;
				function playShotgunExitWiki() {
					if (shotgunBusy) return;
					var gun = document.getElementById('the-shotgun');
					var flash = document.getElementById('shotgun-flash');
					if (!gun) return;
					shotgunBusy = true;
					if (inp) inp.blur();

					gun.src = '/shotgun_1.png';
					gun.classList.remove('recoil');
					gun.classList.add('visible');

					// Resume AudioContext synchronously inside the Esc keydown gesture and schedule all SFX
					if (audioCtx && audioCtx.state === 'suspended') {
						audioCtx.resume().catch(function () {});
					}
					playSfx('switch', 0);
					playSfx('open', 0.18);
					playSfx('shell', 0.62);
					playSfx('shell', 0.90);
					playSfx('close', 1.18);
					playSfx('shot', 1.50);

					setTimeout(function () { gun.src = '/shotgun_2.png'; }, 180);
					setTimeout(function () { gun.src = '/shotgun_3.png'; }, 420);
					setTimeout(function () { gun.src = '/shotgun_4.png'; }, 620);
					setTimeout(function () { gun.src = '/shotgun_5.png'; }, 900);
					setTimeout(function () { gun.src = '/shotgun_6.png'; }, 1180);
					setTimeout(function () { gun.src = '/shotgun_1.png'; }, 1360);

					setTimeout(function () {
						gun.src = '/shotgun_shoot.png';
						gun.classList.add('recoil');
						if (flash) {
							flash.classList.remove('active');
							void flash.offsetWidth;
							flash.classList.add('active');
						}
						shatterTerminal();
					}, 1500);

					setTimeout(function () {
						gun.src = '/shotgun_1.png';
						gun.classList.remove('recoil');
					}, 1680);

					setTimeout(function () {
						gun.classList.remove('visible');
					}, 1950);

					setTimeout(function () {
						window.location.href = '/';
					}, 2300);
				}

				document.addEventListener('keydown', function (e) {
					if (window.twoBudsGameActive) return;
					if (e.key === 'Escape') {
						e.preventDefault();
						playShotgunExitWiki();
					}
				});
			})();
		</script>
	</body>
</html>
"##
    .replace("__SID__", &escaped_sid)
}

pub fn wiki_exec_fragment(output_html: &str, new_cwd: &str, prompt: &str, clear_screen: bool) -> String {
    let escaped_cwd = escape_html(new_cwd);
    let escaped_prompt = escape_html(prompt);
    let clear_oob = if clear_screen {
        r##"<div id="terminal-output" hx-swap-oob="innerHTML"></div>"##
    } else {
        ""
    };
    format!(
        r##"{output_html}{clear_oob}<span id="prompt-path" hx-swap-oob="outerHTML">{escaped_prompt}</span><input id="cwd-input" type="hidden" name="cwd" value="{escaped_cwd}" hx-swap-oob="outerHTML"/>"##
    )
}

pub fn wiki_overlay_fragment(sid: &str) -> String {
    let escaped_sid = escape_html(sid);
    r##"<div class="crt-room crt-overlay-room">
	<div class="crt-bezel">
		<div class="crt-screen" onclick="var i = document.getElementById('cmd-input'); if (i && window.getSelection().toString() === '') i.focus();">
			<div class="crt-topbar">
				<span>CIA DATA SYSTEM // TWO BUDS ARCHIVE</span>
				<a href="#" onclick="event.preventDefault(); window.playShotgunExitWikiOverlay();">[ DISCONNECT (ESC) ]</a>
			</div>
			<div id="term-scroll" class="term-scroll">
				<pre class="term-boot">CENTRAL INTELLIGENCE AGENCY // TERMINAL 04-B
TWO BUDS INTELLIGENCE ARCHIVE v1.968 -- ACCESS GRANTED
------------------------------------------------------------
COMMANDS:
  DIR              LIST FOLDERS AND ARTICLES
  CD &lt;FOLDER&gt;      ENTER FOLDER (CD .. TO GO BACK)
  OPEN &lt;FILE&gt;      OPEN AN ARTICLE (.TXT OPTIONAL)
  HELP             SHOW ALL COMMANDS
  CLS              CLEAR SCREEN
  TAB              AUTOCOMPLETE COMMANDS, FOLDERS &amp; FILES
  ESC              DISCONNECT AND RETURN TO TWO BUDS TV</pre>
				<div id="terminal-output"></div>
			</div>
			<form
				id="term-form"
				class="term-input-form"
				hx-post="/wiki/exec"
				hx-target="#terminal-output"
				hx-swap="beforeend"
				hx-on::after-request="var inp = document.getElementById('cmd-input'); if (inp) { inp.value = ''; inp.focus(); } var sc = document.getElementById('term-scroll'); if (sc) sc.scrollTop = sc.scrollHeight;"
			>
				<span id="prompt-path">C:\WIKI&gt;</span>
				<input id="cwd-input" type="hidden" name="cwd" value=""/>
				<input id="sid-input" type="hidden" name="sid" value="__SID__"/>
				<input
					id="cmd-input"
					name="cmd"
					type="text"
					autocomplete="off"
					autocorrect="off"
					autocapitalize="off"
					spellcheck="false"
					placeholder="TYPE DIR, CD, OPEN, OR HELP..."
				/>
			</form>
			<div id="crt-game-slot"></div>
		</div>
		<div class="crt-led-bar">
			<span><span class="crt-led"></span>PWR // PHOSPHOR CRT-68</span>
			<span>TWO BUDS ARCHIVE // CLEARANCE: TOP SECRET</span>
		</div>
	</div>
</div>
<script>
	window.scrollTerm = function () {
		var sc = document.getElementById('term-scroll');
		if (sc) sc.scrollTop = sc.scrollHeight;
		var inp = document.getElementById('cmd-input');
		if (inp) inp.focus();
	};
	(function () {
		var overlay = document.getElementById('wiki-overlay');
		var inp = document.getElementById('cmd-input');
		var form = document.getElementById('term-form');
		if (overlay) {
			requestAnimationFrame(function () {
				overlay.classList.add('open');
				if (inp) inp.focus();
			});
		}

		var history = [];
		var histIdx = -1;
		var tabMatches = [];
		var tabIdx = 0;
		var tabBaseCmd = '';
		var COMMANDS = ['DIR', 'CD', 'OPEN', 'HELP', 'CLS', 'CLEAR', 'WHOAMI', 'SNAKE', 'EXIT'];

		function resetTab() {
			tabMatches = [];
			tabIdx = 0;
			tabBaseCmd = '';
		}

		if (form) {
			form.addEventListener('submit', function () {
				var val = inp.value.trim();
				if (val) {
					history.push(val);
					histIdx = history.length;
				}
				resetTab();
			});
		}

		if (inp) {
			inp.addEventListener('input', resetTab);
			inp.addEventListener('keydown', function (e) {
				if (e.key === 'Tab') {
					e.preventDefault();
					var val = inp.value;
					if (tabMatches.length > 1) {
						tabIdx = (tabIdx + 1) % tabMatches.length;
						inp.value = tabBaseCmd + tabMatches[tabIdx];
						return;
					}
					var spaceIdx = val.indexOf(' ');
					if (spaceIdx === -1) {
						var pfx = val.trim().toUpperCase();
						var hits = COMMANDS.filter(function (c) { return c.indexOf(pfx) === 0; });
						if (hits.length === 1) {
							inp.value = hits[0] + (hits[0] === 'CD' || hits[0] === 'OPEN' ? ' ' : '');
						} else if (hits.length > 1) {
							tabMatches = hits;
							tabIdx = 0;
							tabBaseCmd = '';
							inp.value = hits[0];
						}
						return;
					}
					var cmd = val.slice(0, spaceIdx).trim().toUpperCase();
					var arg = val.slice(spaceIdx + 1).trim();
					var cwdEl = document.getElementById('cwd-input');
					var cwd = cwdEl ? cwdEl.value : '';
					fetch('/wiki/complete?cwd=' + encodeURIComponent(cwd) + '&cmd=' + encodeURIComponent(cmd) + '&prefix=' + encodeURIComponent(arg))
						.then(function (r) { return r.json(); })
						.then(function (list) {
							if (!list || list.length === 0) return;
							tabBaseCmd = cmd + ' ';
							if (list.length === 1) {
								inp.value = tabBaseCmd + list[0];
							} else {
								tabMatches = list;
								tabIdx = 0;
								inp.value = tabBaseCmd + list[0];
							}
						})
						.catch(function () {});
					return;
				}
				if (e.key === 'ArrowUp') {
					if (history.length > 0 && histIdx > 0) {
						e.preventDefault();
						histIdx--;
						inp.value = history[histIdx];
						resetTab();
					}
				} else if (e.key === 'ArrowDown') {
					if (histIdx < history.length - 1) {
						e.preventDefault();
						histIdx++;
						inp.value = history[histIdx];
						resetTab();
					} else {
						histIdx = history.length;
						inp.value = '';
						resetTab();
					}
				}
			});
		}
	})();
</script>"##
    .replace("__SID__", &escaped_sid)
}

pub fn game_crt_fragment() -> String {
    r##"<div id="crt-game-slot" hx-swap-oob="innerHTML">
	<div id="crt-game-stage">
		<canvas id="game-canvas"></canvas>
		<div id="crosshair"></div>
		<div id="hud-bottom-left">
			<div id="hud-round">ROUND 1</div>
			<div id="hud-points">500</div>
			<div id="hud-hp">HP 100</div>
		</div>
		<div id="hud-bottom-right">
			<div id="weapon-name">OLYMPIA</div>
			<div id="ammo-display"><span id="ammo-mag">2</span> / <span id="ammo-res">38</span></div>
		</div>
		<div id="start-overlay">
			<h1 id="pause-title">ELEMENT 115</h1>
			<div class="pause-menu-btns">
				<button type="button" id="game-resume-btn" class="pause-btn">[ RESUME CARNAGE ]</button>
				<button type="button" id="game-quit-btn" class="pause-btn quit-btn" onclick="window.stopTwoBudsGame && window.stopTwoBudsGame();">[ QUIT ]</button>
			</div>
			<div class="controls-hint">WASD MOVE &middot; MOUSE LOOK &middot; CLICK SHOOT &middot; R RELOAD &middot; ESC PAUSE</div>
		</div>
	</div>
	<script>
		(function () {
			function boot() {
				if (window.initTwoBudsGame) {
					window.initTwoBudsGame();
				}
			}
			if (window.initTwoBudsGame) {
				boot();
			} else {
				var s = document.createElement('script');
				s.src = '/js/game.js?v=7';
				s.onload = boot;
				document.body.appendChild(s);
			}
		})();
	</script>
</div>"##
        .to_string()
}

pub fn snake_crt_fragment() -> String {
    r##"<div id="crt-game-slot" hx-swap-oob="innerHTML">
	<div id="crt-snake-stage">
		<canvas id="snake-canvas" width="480" height="360"></canvas>
		<div id="snake-hud-top-left">
			<div id="snake-hud-score">SCORE 0</div>
			<div id="snake-hud-length">LENGTH 3</div>
		</div>
		<div id="snake-hud-top-right">
			<div id="snake-hud-best">BEST 0</div>
		</div>
		<div id="snake-start-overlay">
			<h1 id="snake-title">SNAKE.EXE</h1>
			<div class="snake-subtitle">TWO BUDS CLASSIFIED // PHOSPHOR GRID v1.0</div>
			<div class="pause-menu-btns">
				<button type="button" id="snake-start-btn" class="pause-btn">[ INSERT COIN / START ]</button>
				<button type="button" data-snake-quit class="pause-btn quit-btn">[ QUIT TO TERMINAL ]</button>
			</div>
			<div class="controls-hint">ARROWS / WASD STEER &middot; SPACE PAUSE &middot; R RESTART &middot; ESC QUIT</div>
		</div>
		<div id="snake-over-overlay" class="hidden">
			<h1 id="snake-over-title">SIGNAL LOST</h1>
			<div class="snake-over-stats">
				<div id="snake-over-score">SCORE 0</div>
				<div id="snake-over-best">BEST 0</div>
			</div>
			<div class="pause-menu-btns">
				<button type="button" id="snake-again-btn" class="pause-btn">[ PLAY AGAIN ]</button>
				<button type="button" data-snake-quit class="pause-btn quit-btn">[ QUIT TO TERMINAL ]</button>
			</div>
			<div class="controls-hint">PRESS R OR CLICK PLAY AGAIN &middot; ESC QUIT</div>
		</div>
	</div>
	<script>
		(function () {
			function boot() {
				if (window.initSnakeGame) {
					window.initSnakeGame();
				}
			}
			if (window.initSnakeGame) {
				boot();
			} else {
				var s = document.createElement('script');
				s.src = '/js/snake.js?v=2';
				s.onload = boot;
				document.body.appendChild(s);
			}
		})();
	</script>
</div>"##
        .to_string()
}

pub fn game_page() -> String {
    r##"<!DOCTYPE html>
<html lang="en">
	<head>
		<meta charset="utf-8"/>
		<meta name="viewport" content="width=device-width, initial-scale=1"/>
		<title>[TWO BUDS] - ELEMENT 115</title>
		<link rel="icon" type="image/png" href="/favicon.ico">
		<link rel="stylesheet" href="/css/style.css?v=20"/>
		<style>
			html, body {
				margin: 0;
				padding: 0;
				width: 100%;
				height: 100%;
				overflow: hidden;
				background: #040505;
				font-family: "Courier New", "Lucida Console", ui-monospace, monospace;
			}
			#wiki-overlay {
				opacity: 1;
				pointer-events: auto;
			}
		</style>
	</head>
	<body>
		<div id="wiki-overlay" class="open">
			<div class="crt-room crt-overlay-room">
				<div class="crt-bezel">
					<div class="crt-screen">
						<div id="crt-game-slot">
							<div id="crt-game-stage">
								<canvas id="game-canvas"></canvas>
								<div id="crosshair"></div>
								<div id="hud-bottom-left">
									<div id="hud-round">ROUND 1</div>
									<div id="hud-points">500</div>
									<div id="hud-hp">HP 100</div>
								</div>
								<div id="hud-bottom-right">
									<div id="weapon-name">OLYMPIA</div>
									<div id="ammo-display"><span id="ammo-mag">2</span> / <span id="ammo-res">38</span></div>
								</div>
								<div id="start-overlay">
									<h1 id="pause-title">ELEMENT 115</h1>
									<div class="pause-menu-btns">
										<button type="button" id="game-resume-btn" class="pause-btn">[ RESUME CARNAGE ]</button>
										<a id="game-quit-btn" class="pause-btn quit-btn" href="/wiki">[ QUIT ]</a>
									</div>
									<div class="controls-hint">WASD MOVE &middot; MOUSE LOOK &middot; CLICK SHOOT &middot; R RELOAD &middot; ESC PAUSE</div>
								</div>
							</div>
						</div>
					</div>
					<div class="crt-led-bar">
						<span><span class="crt-led"></span>PWR // PHOSPHOR CRT-68</span>
						<span>TWO BUDS ARCHIVE // ELEMENT 115</span>
					</div>
				</div>
			</div>
		</div>
		<script src="/js/game.js?v=7"></script>
		<script>
			window.addEventListener('load', function () {
				if (window.initTwoBudsGame) window.initTwoBudsGame();
			});
		</script>
		</body>
		</html>
		"##
		.to_string()
		}

		fn url_encode_segment(input: &str) -> String {
		let mut out = String::new();
		for &b in input.as_bytes() {
		match b {
		b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
		out.push(b as char)
		}
		_ => out.push_str(&format!("%{b:02X}")),
		}
		}
		out
		}

		fn js_string_escape(input: &str) -> String {
		input
		.replace('\\', "\\\\")
		.replace('"', "\\\"")
		.replace('\n', "\\n")
		}

fn gallery_section_html() -> String {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir("public/gallery") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let lower = name.to_ascii_lowercase();
            if ["png", "jpg", "jpeg", "webp", "gif"]
                .iter()
                .any(|ext| lower.ends_with(ext))
            {
                names.push(name);
            }
        }
    }
    names.sort_by(|a, b| a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()));

    let mut items = String::new();
    let mut gallery_js = String::new();
    for (i, name) in names.iter().enumerate() {
        let url = format!("/gallery/{}", url_encode_segment(name));
        let alt = escape_html(name);
        items.push_str(&format!(
            "\t\t\t<button type=\"button\" class=\"g-thumb\" data-index=\"{i}\" aria-label=\"{alt}\">\n\t\t\t\t<img src=\"{url}\" loading=\"lazy\" decoding=\"async\" alt=\"{alt}\"/>\n\t\t\t\t<span class=\"g-caption\">{alt}</span>\n\t\t\t</button>\n"
        ));
        gallery_js.push_str(&format!(
            "\t\t{{ src: \"{}\", name: \"{}\" }},\n",
            url,
            js_string_escape(name)
        ));
    }
    if items.is_empty() {
        items = "\t\t\t<p class=\"g-empty\">No images yet.</p>\n".to_string();
    }

    r##"<section id="gallery-section">
	<style>
		/* The base stylesheet locks the page to a 100vh viewport for the
		   video/terminal layout. The gallery lives below the fold, so
		   release the lock here (index page only) to let users scroll. */
		html { height: auto; overflow: visible; }
		body { height: auto; min-height: 100vh; overflow: visible; }
		/* While the terminal overlay is up, lock scrolling again; the
		   main page stays scrollable when it is closed. */
		html.terminal-open { height: 100%; overflow: hidden; }
		html.terminal-open body { height: 100vh; overflow: hidden; }
		#gallery-section {
			max-width: 1200px;
			margin: 48px auto 0;
			padding: 0 24px;
			box-sizing: border-box;
			text-align: left;
		}
		#gallery-section h2 {
			margin: 0 0 24px;
			font-family: 'SugarpunchDEMO', 'Helvetica Neue', Arial, sans-serif;
			font-size: 34px;
			font-weight: 700;
			letter-spacing: 0.08em;
			text-transform: uppercase;
			color: #ffffff;
		}
		#gallery-section .g-grid {
			display: grid;
			grid-template-columns: repeat(2, 1fr);
			gap: 18px;
		}
		#gallery-section .g-thumb {
			padding: 0;
			background: none;
			border: none;
			cursor: pointer;
			text-align: left;
			font-family: 'Helvetica Neue', Arial, sans-serif;
			transition: opacity 0.15s ease;
		}
		#gallery-section .g-thumb:hover {
			opacity: 0.85;
		}
		#gallery-section .g-thumb img {
			display: block;
			width: 100%;
			aspect-ratio: 16 / 9;
			object-fit: cover;
			margin-bottom: 8px;
			box-shadow: 0 6px 18px rgba(0, 0, 0, 0.55);
		}
		#gallery-section .g-caption {
			display: block;
			padding-top: 8px;
			font-size: 13px;
			color: #8a8578;
			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;
		}
		#gallery-section .g-empty {
			grid-column: 1 / -1;
			text-align: center;
			color: #8a8578;
		}
		#g-lightbox {
			position: fixed;
			inset: 0;
			z-index: 100;
			display: none;
			align-items: center;
			justify-content: center;
			flex-direction: column;
			background: rgba(245, 242, 236, 0.97);
			padding: 24px;
			box-sizing: border-box;
		}
		#g-lightbox.open { display: flex; }
		#g-lightbox img {
			max-width: 94vw;
			max-height: 82vh;
			object-fit: contain;
			background: #ffffff;
			padding: 10px;
			border: 1px solid #e0dbd0;
			box-shadow: 0 12px 40px rgba(35, 35, 35, 0.25);
		}
		#g-lightbox .g-lb-caption {
			margin-top: 16px;
			font-family: Georgia, serif;
			font-size: 15px;
			color: #232323;
			text-align: center;
		}
		#g-lightbox .g-lb-counter {
			margin-top: 4px;
			font-family: 'Helvetica Neue', Arial, sans-serif;
			font-size: 12px;
			letter-spacing: 0.14em;
			color: #8a8578;
		}
		#g-lightbox .g-lb-btn {
			position: absolute;
			padding: 10px 18px;
			background: #ffffff;
			border: 1px solid #cfc9bb;
			border-radius: 999px;
			color: #232323;
			font-family: 'Helvetica Neue', Arial, sans-serif;
			font-size: 15px;
			cursor: pointer;
			box-shadow: 0 2px 8px rgba(35, 35, 35, 0.12);
		}
		#g-lightbox .g-lb-btn:hover { background: #232323; color: #f5f2ec; }
		#g-lb-prev { left: 20px; top: 50%; transform: translateY(-50%); }
		#g-lb-next { right: 20px; top: 50%; transform: translateY(-50%); }
		#g-lb-close { top: 20px; right: 20px; }
		@media (max-width: 640px) {
			#gallery-section .g-grid { grid-template-columns: 1fr; gap: 12px; }
			#g-lb-prev { left: 8px; }
			#g-lb-next { right: 8px; }
		}
	</style>
	<h2>The Gallery</h2>
	<div class="g-grid">
__ITEMS__
	</div>
</section>
<div id="g-lightbox" role="dialog" aria-modal="true" aria-label="Image viewer">
	<button type="button" class="g-lb-btn" id="g-lb-close">Close</button>
	<button type="button" class="g-lb-btn" id="g-lb-prev">&#8592;</button>
	<img id="g-lb-img" src="" alt=""/>
	<button type="button" class="g-lb-btn" id="g-lb-next">&#8594;</button>
	<div class="g-lb-caption" id="g-lb-caption"></div>
	<div class="g-lb-counter" id="g-lb-counter"></div>
</div>
<script>
	var GALLERY = [
__GALLERY_JS__
	];
	var gLightbox = document.getElementById('g-lightbox');
	var gLightboxImg = document.getElementById('g-lb-img');
	var gLightboxCaption = document.getElementById('g-lb-caption');
	var gLightboxCounter = document.getElementById('g-lb-counter');
	var gCurrent = 0;
	function openGallery(index) {
		if (!GALLERY.length) return;
		gCurrent = ((index % GALLERY.length) + GALLERY.length) % GALLERY.length;
		gLightboxImg.src = GALLERY[gCurrent].src;
		gLightboxImg.alt = GALLERY[gCurrent].name;
		gLightboxCaption.textContent = GALLERY[gCurrent].name;
		gLightboxCounter.textContent = (gCurrent + 1) + ' / ' + GALLERY.length;
		gLightbox.classList.add('open');
		document.body.style.overflow = 'hidden';
	}
	function closeGallery() {
		gLightbox.classList.remove('open');
		document.body.style.overflow = '';
		gLightboxImg.src = '';
	}
	document.querySelectorAll('.g-thumb').forEach(function (btn) {
		btn.addEventListener('click', function () {
			openGallery(parseInt(btn.getAttribute('data-index'), 10));
		});
	});
	document.getElementById('g-lb-close').addEventListener('click', closeGallery);
	document.getElementById('g-lb-prev').addEventListener('click', function () { openGallery(gCurrent - 1); });
	document.getElementById('g-lb-next').addEventListener('click', function () { openGallery(gCurrent + 1); });
	gLightbox.addEventListener('click', function (e) {
		if (e.target === gLightbox) closeGallery();
	});
	document.addEventListener('keydown', function (e) {
		if (!gLightbox.classList.contains('open')) return;
		if (e.key === 'Escape') closeGallery();
		else if (e.key === 'ArrowLeft') openGallery(gCurrent - 1);
		else if (e.key === 'ArrowRight') openGallery(gCurrent + 1);
	});
	// Lock page scroll only while the terminal overlay is open.
	document.addEventListener('DOMContentLoaded', function () {
		var overlay = document.getElementById('wiki-overlay');
		if (!overlay || !window.MutationObserver) return;
		var syncScrollLock = function () {
			document.documentElement.classList.toggle('terminal-open', overlay.classList.contains('open'));
		};
		new MutationObserver(syncScrollLock).observe(overlay, { attributes: true, attributeFilter: ['class'] });
		syncScrollLock();
	});
</script>"##
    .replace("__ITEMS__", &items)
    .replace("__GALLERY_JS__", &gallery_js)
}
