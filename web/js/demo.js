// Builds a synthetic brightfield image with droplets and cloud-like groups.

export function createDemoImage() {
  const w = 1440;
  const h = 1000;
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');

  const background = ctx.createLinearGradient(0, 0, w, h);
  background.addColorStop(0, '#eef1e7');
  background.addColorStop(0.55, '#e3e8dc');
  background.addColorStop(1, '#d5dccf');
  ctx.fillStyle = background;
  ctx.fillRect(0, 0, w, h);

  // Soft out-of-focus blobs give the image some texture.
  for (let i = 0; i < 26; i++) {
    const x = Math.random() * w;
    const y = Math.random() * h;
    const r = 30 + Math.random() * 100;
    const glow = ctx.createRadialGradient(x, y, 0, x, y, r);
    glow.addColorStop(0, 'rgba(120, 140, 120, 0.10)');
    glow.addColorStop(1, 'rgba(120, 140, 120, 0)');
    ctx.fillStyle = glow;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fill();
  }

  const gauss = () => {
    let u = 0;
    let v = 0;
    while (u === 0) u = Math.random();
    while (v === 0) v = Math.random();
    return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v);
  };

  const centers = [
    [w * 0.3, h * 0.34],
    [w * 0.63, h * 0.62],
    [w * 0.78, h * 0.24],
    [w * 0.2, h * 0.75],
  ];

  const droplets = [];
  for (let i = 0; i < 170; i++) {
    let x;
    let y;
    if (Math.random() < 0.76) {
      const center = centers[(Math.random() * centers.length) | 0];
      x = center[0] + gauss() * 62;
      y = center[1] + gauss() * 62;
      if (x < 20 || x > w - 20 || y < 20 || y > h - 20) {
        x = 40 + Math.random() * (w - 80);
        y = 40 + Math.random() * (h - 80);
      }
    } else {
      x = 30 + Math.random() * (w - 60);
      y = 30 + Math.random() * (h - 60);
    }
    const r = 5 + Math.pow(Math.random(), 1.7) * 22;
    droplets.push({ x, y, r });
  }

  // A few touching pairs make the splitting option visible.
  for (let i = 0; i < 8; i++) {
    const base = droplets[(Math.random() * droplets.length) | 0];
    droplets.push({
      x: base.x + base.r * 1.5,
      y: base.y + (Math.random() - 0.5) * base.r,
      r: base.r * (0.8 + Math.random() * 0.3),
    });
  }

  for (const drop of droplets) {
    const shade = ctx.createRadialGradient(
      drop.x - drop.r * 0.4,
      drop.y - drop.r * 0.4,
      drop.r * 0.05,
      drop.x,
      drop.y,
      drop.r
    );
    shade.addColorStop(0, '#b9c3b3');
    shade.addColorStop(0.55, '#93a08f');
    shade.addColorStop(1, '#6f7f71');
    ctx.save();
    ctx.globalAlpha = 0.94;
    ctx.fillStyle = shade;
    ctx.beginPath();
    ctx.arc(drop.x, drop.y, drop.r, 0, Math.PI * 2);
    ctx.fill();
    ctx.globalAlpha = 0.5;
    ctx.strokeStyle = '#4f5f52';
    ctx.lineWidth = 1.4;
    ctx.stroke();
    ctx.restore();
  }

  // Uneven illumination plus sensor noise.
  const vignette = ctx.createRadialGradient(w * 0.45, h * 0.5, h * 0.25, w * 0.5, h * 0.5, h * 0.95);
  vignette.addColorStop(0, 'rgba(255, 255, 255, 0)');
  vignette.addColorStop(1, 'rgba(70, 86, 74, 0.28)');
  ctx.fillStyle = vignette;
  ctx.fillRect(0, 0, w, h);

  const image = ctx.getImageData(0, 0, w, h);
  const data = image.data;
  for (let i = 0; i < data.length; i += 4) {
    const noise = (Math.random() - 0.5) * 9;
    data[i] += noise;
    data[i + 1] += noise;
    data[i + 2] += noise;
  }
  ctx.putImageData(image, 0, 0);

  return canvas;
}
