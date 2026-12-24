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
		<link rel="stylesheet" href="/css/style.css?v=7"/>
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
				<img
					id="playButton"
					class="play_button"
					src="/play_button.png"
					alt="Play"
					hx-get="/tv/interstitial"
					hx-target="#video-container"
					hx-swap="innerHTML"
				/>
			</div>
			<div id="social-links-container">
				<a href="https://www.youtube.com/channel/UCoJRtvFq6wKvv5YCeocfQIw"><img src="/youtube_logo.png" class="social-links" alt="YouTube"/></a>
				<a href="https://twitter.com/twobuds_?s=20"><img src="/twitter_logo.png" class="social-links" alt="Twitter"/></a>
				<a href="https://discord.com/invite/uU8RWNh"><img src="/discord_logo.png" class="social-links" alt="Discord"/></a>
				<a href="https://github.com/Deasonfun/twobuds.club"><img src="/github_logo.png" class="social-links" alt="GitHub"/></a>
			</div>
		</center>
		<img id="the-hand" src="/the_hand.png?v=5" alt="" aria-hidden="true"/>
		<script>
			(function () {
				var p = new Image();
				p.src = '/the_hand_press.png?v=5';
			})();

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

				// Single tight beat at 25% (300ms): recoil dip + IR & power button flash together
				theHandTimers.push(setTimeout(function () {
					hand.src = '/the_hand_press.png?v=5';
				}, 300));
				// 54% (650ms): release and lower back down
				theHandTimers.push(setTimeout(function () {
					hand.src = '/the_hand.png?v=5';
				}, 650));
			};

			document.addEventListener('keydown', function (e) {
				if (!document.body.classList.contains('theater-mode')) return;
				var tag = e.target && e.target.tagName;
				if (tag === 'INPUT' || tag === 'TEXTAREA') return;

				if (e.key === 'Escape') {
					window.flashTheHand();
					document.body.classList.remove('theater-mode');
					var theaterBtn = document.getElementById('theater-toggle-btn');
					if (theaterBtn) {
						htmx.ajax('GET', '/tv/theater/toggle?active=false', {
							target: '#theater-toggle-btn',
							swap: 'outerHTML'
						});
					}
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
		<video
			src="/content/video/support/snow2.mp4"
			class="interstitial"
			autoplay
			loop
			playsinline
			hx-get="/tv/next"
			hx-vals='js:{theater: document.body.classList.contains("theater-mode")}'
			hx-trigger="load delay:750ms"
			hx-target="#video-container"
			hx-swap="innerHTML"
		></video>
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
		<link rel="stylesheet" href="/css/style.css?v=7"/>
		<script src="/js/htmx.min.js"></script>
		<style>
			body,
			html {
				overflow: hidden;
				margin: 0;
				padding: 0;
				height: 100%;
			}
			#background-img {
				position: absolute;
				width: 100%;
				height: 100%;
				object-fit: cover;
				z-index: -1;
				opacity: 100%;
				transition: opacity 2s ease-in-out, width 2s ease-in-out;
			}
			#background-img.fade {
				opacity: 0;
				width: 80%;
			}
			#cube_vid {
				position: absolute;
				width: 100%;
				height: 100%;
				object-fit: cover;
				z-index: -1;
				opacity: 0%;
				transition: opacity 2s ease-in-out;
			}
			#cube_vid.fade {
				opacity: 1;
			}
			#logo-button {
				position: absolute;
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
