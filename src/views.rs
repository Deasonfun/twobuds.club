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
		<link rel="stylesheet" href="/css/style.css?v=11"/>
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
			<div id="social-links-container">
				<a href="https://www.youtube.com/channel/UCoJRtvFq6wKvv5YCeocfQIw"><img src="/youtube_logo.png" class="social-links" alt="YouTube"/></a>
				<a href="https://twitter.com/twobuds_?s=20"><img src="/twitter_logo.png" class="social-links" alt="Twitter"/></a>
				<a href="https://discord.com/invite/uU8RWNh"><img src="/discord_logo.png" class="social-links" alt="Discord"/></a>
				<a href="https://github.com/Deasonfun/twobuds.club"><img src="/github_logo.png" class="social-links" alt="GitHub"/></a>
			</div>
		</center>
		<img id="the-hand" src="/the_hand.png?v=5" alt="" aria-hidden="true"/>
		<img id="the-shotgun" src="/shotgun_1.png" alt="" aria-hidden="true"/>
		<div id="shotgun-flash" aria-hidden="true"></div>
		<canvas id="shatter-canvas" aria-hidden="true"></canvas>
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

			document.addEventListener('keydown', function (e) {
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
		<link rel="stylesheet" href="/css/style.css?v=11"/>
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
