/**
 * The 25th Hour - Dynamic 24-Hour Landscape Engine
 * Inspired by Louis Coyle's "The 25th Hour" (louie.co.nz/25th_hour)
 */

(function () {
  'use strict';

  // 24-Hour Color Keyframes (hour: [skyTop, skyBottom, sunMoonColor, sunMoonGlow, mountainFar, mountainMid, mountainNear, waterTop, waterBottom, starOpacity, towerLight])
  const PALETTES = [
    { hour: 0,   sky: ['#050816', '#0d1830'], sun: '#e2e8f0', glow: 'rgba(226,232,240,0.2)', far: '#0c142b', mid: '#090f21', near: '#050914', water: ['#0c162d', '#050816'], stars: 0.9, light: 1.0 },
    { hour: 4,   sky: ['#080c1e', '#191b35'], sun: '#cbd5e1', glow: 'rgba(203,213,225,0.15)', far: '#111833', mid: '#0b1124', near: '#060a17', water: ['#121933', '#080c1e'], stars: 0.8, light: 1.0 },
    { hour: 5.5, sky: ['#1c183a', '#4a2840'], sun: '#fde047', glow: 'rgba(253,224,71,0.25)', far: '#281c3b', mid: '#1c142d', near: '#0f0a1c', water: ['#281d3b', '#1c183a'], stars: 0.3, light: 0.8 },
    { hour: 6.5, sky: ['#5c2e46', '#df744a'], sun: '#fbbf24', glow: 'rgba(251,191,36,0.5)', far: '#4a2538', mid: '#321626', near: '#1a0914', water: ['#5a2d45', '#381c2f'], stars: 0.0, light: 0.3 },
    { hour: 8,   sky: ['#4b6584', '#e1a67a'], sun: '#fef08a', glow: 'rgba(254,240,138,0.6)', far: '#414e66', mid: '#2c3647', near: '#171e29', water: ['#4b6584', '#37475c'], stars: 0.0, light: 0.0 },
    { hour: 12,  sky: ['#2d6898', '#99c2db'], sun: '#ffffff', glow: 'rgba(255,255,255,0.7)', far: '#335875', mid: '#204059', near: '#122738', water: ['#3b6d94', '#264e6e'], stars: 0.0, light: 0.0 },
    { hour: 16,  sky: ['#3b688c', '#dca578'], sun: '#fef08a', glow: 'rgba(254,240,138,0.6)', far: '#3e4e66', mid: '#2c384a', near: '#18202c', water: ['#415b78', '#2b4059'], stars: 0.0, light: 0.0 },
    { hour: 18,  sky: ['#41264b', '#cf5d44'], sun: '#f97316', glow: 'rgba(249,115,22,0.6)', far: '#412242', mid: '#2d142d', near: '#170817', water: ['#4a2948', '#2c142c'], stars: 0.0, light: 0.4 },
    { hour: 19.5, sky: ['#1f183d', '#542643'], sun: '#fb923c', glow: 'rgba(251,146,60,0.3)', far: '#271838', mid: '#190e26', near: '#0c0614', water: ['#261938', '#140c21'], stars: 0.4, light: 0.9 },
    { hour: 21,  sky: ['#0b1026', '#1a223f'], sun: '#e2e8f0', glow: 'rgba(226,232,240,0.2)', far: '#111b38', mid: '#0a1024', near: '#050814', water: ['#121d3b', '#0a0f21'], stars: 0.85, light: 1.0 },
    { hour: 24,  sky: ['#050816', '#0d1830'], sun: '#e2e8f0', glow: 'rgba(226,232,240,0.2)', far: '#0c142b', mid: '#090f21', near: '#050914', water: ['#0c162d', '#050816'], stars: 0.9, light: 1.0 }
  ];

  function hexToRgb(hex) {
    hex = hex.replace('#', '');
    if (hex.length === 3) {
      hex = hex.split('').map(c => c + c).join('');
    }
    const num = parseInt(hex, 16);
    return [(num >> 16) & 255, (num >> 8) & 255, num & 255];
  }

  function rgbToHex(r, g, b) {
    return '#' + [r, g, b].map(x => Math.round(x).toString(16).padStart(2, '0')).join('');
  }

  function lerpColor(c1, c2, t) {
    const rgb1 = hexToRgb(c1);
    const rgb2 = hexToRgb(c2);
    return rgbToHex(
      rgb1[0] + (rgb2[0] - rgb1[0]) * t,
      rgb1[1] + (rgb2[1] - rgb1[1]) * t,
      rgb1[2] + (rgb2[2] - rgb1[2]) * t
    );
  }

  function getCurrentPalette(timeHours) {
    let prev = PALETTES[0];
    let next = PALETTES[PALETTES.length - 1];

    for (let i = 0; i < PALETTES.length - 1; i++) {
      if (timeHours >= PALETTES[i].hour && timeHours <= PALETTES[i + 1].hour) {
        prev = PALETTES[i];
        next = PALETTES[i + 1];
        break;
      }
    }

    const span = next.hour - prev.hour;
    const progress = span === 0 ? 0 : (timeHours - prev.hour) / span;

    return {
      skyTop: lerpColor(prev.sky[0], next.sky[0], progress),
      skyBottom: lerpColor(prev.sky[1], next.sky[1], progress),
      sunColor: lerpColor(prev.sun, next.sun, progress),
      farMountain: lerpColor(prev.far, next.far, progress),
      midMountain: lerpColor(prev.mid, next.mid, progress),
      nearMountain: lerpColor(prev.near, next.near, progress),
      waterTop: lerpColor(prev.water[0], next.water[0], progress),
      waterBottom: lerpColor(prev.water[1], next.water[1], progress),
      starsOpacity: prev.stars + (next.stars - prev.stars) * progress,
      towerLightOpacity: prev.light + (next.light - prev.light) * progress
    };
  }

  // Generate random star positions once
  function generateStars(container, count = 120) {
    container.innerHTML = '';
    for (let i = 0; i < count; i++) {
      const star = document.createElement('div');
      star.className = 'star';
      const x = Math.random() * 100;
      const y = Math.random() * 58; // top 58% of sky
      const size = Math.random() * 2 + 1;
      const duration = 2 + Math.random() * 4;
      const delay = Math.random() * 3;

      star.style.left = `${x}%`;
      star.style.top = `${y}%`;
      star.style.width = `${size}px`;
      star.style.height = `${size}px`;
      star.style.animation = `twinkle ${duration}s ease-in-out ${delay}s infinite`;
      container.appendChild(star);
    }
  }

  function updateLandscape() {
    const now = new Date();
    const hours = now.getHours() + now.getMinutes() / 60 + now.getSeconds() / 3600;
    const palette = getCurrentPalette(hours);

    // Apply colors to CSS custom properties
    const root = document.documentElement;
    root.style.setProperty('--sky-top', palette.skyTop);
    root.style.setProperty('--sky-bottom', palette.skyBottom);
    root.style.setProperty('--far-mountain', palette.farMountain);
    root.style.setProperty('--mid-mountain', palette.midMountain);
    root.style.setProperty('--near-mountain', palette.nearMountain);
    root.style.setProperty('--water-top', palette.waterTop);
    root.style.setProperty('--water-bottom', palette.waterBottom);
    root.style.setProperty('--stars-opacity', palette.starsOpacity);
    root.style.setProperty('--tower-light-opacity', palette.towerLightOpacity);

    // Position Sun/Moon along an arc across the sky
    // 06:00 is sunrise (left ~15%), 12:00 is noon (center ~50%), 18:00 is sunset (right ~85%)
    const sunEl = document.getElementById('celestial-body');
    const sunGlow = document.getElementById('celestial-glow');
    if (sunEl) {
      let isDay = hours >= 6 && hours < 18;
      let cycleProgress = isDay ? (hours - 6) / 12 : ((hours + 6) % 24) / 12;

      // Arc coordinates
      const posX = 15 + cycleProgress * 70; // 15% to 85% width
      const posY = 55 - Math.sin(cycleProgress * Math.PI) * 42; // height arc

      sunEl.style.left = `${posX}%`;
      sunEl.style.top = `${posY}%`;
      sunEl.style.background = palette.sunColor;

      if (sunGlow) {
        sunGlow.style.left = `${posX}%`;
        sunGlow.style.top = `${posY}%`;
        sunGlow.style.background = isDay ? 'rgba(255,230,150,0.35)' : 'rgba(220,230,255,0.18)';
      }
    }

    // Update Digital Clock
    const clockEl = document.getElementById('ambient-clock-time');
    const dateEl = document.getElementById('ambient-clock-date');
    if (clockEl) {
      const h = String(now.getHours()).padStart(2, '0');
      const m = String(now.getMinutes()).padStart(2, '0');
      const s = String(now.getSeconds()).padStart(2, '0');
      clockEl.textContent = `${h}:${m}:${s}`;
    }
    if (dateEl) {
      const options = { weekday: 'short', month: 'short', day: 'numeric' };
      dateEl.textContent = now.toLocaleDateString('en-US', options).toUpperCase();
    }
  }

  window.init25thHour = function () {
    const starContainer = document.getElementById('star-field');
    if (starContainer) {
      generateStars(starContainer);
    }
    updateLandscape();
    setInterval(updateLandscape, 1000);
  };
})();
