<script setup>
import { onMounted, onUnmounted, ref } from 'vue'

const canvasRef = ref(null)

onMounted(() => {
  const canvas = canvasRef.value
  if (!canvas) return
  
  const ctx = canvas.getContext('2d')
  let animationFrameId
  let stars = []

  const initStars = () => {
    stars = []
    for(let i = 0; i < 200; i++) {
      stars.push({
        x: Math.random() * canvas.width,
        y: Math.random() * canvas.height,
        radius: Math.random() * 1.5,
        alpha: Math.random(),
        speed: Math.random() * 0.3 + 0.1
      })
    }
  }

  const resize = () => {
    canvas.width = window.innerWidth
    canvas.height = window.innerHeight
    initStars()
  }
  
  window.addEventListener('resize', resize)
  resize()

  const draw = () => {
    ctx.clearRect(0, 0, canvas.width, canvas.height)
    
    const gradient = ctx.createLinearGradient(0, 0, 0, canvas.height)
    gradient.addColorStop(0, '#0b0f19')
    gradient.addColorStop(1, '#1a1025')
    ctx.fillStyle = gradient
    ctx.fillRect(0, 0, canvas.width, canvas.height)

    stars.forEach(star => {
      ctx.fillStyle = `rgba(255, 255, 255, ${star.alpha})`
      ctx.beginPath()
      ctx.arc(star.x, star.y, star.radius, 0, Math.PI * 2)
      ctx.fill()
      
      star.y -= star.speed
      star.alpha += (Math.random() - 0.5) * 0.05
      if(star.alpha < 0.1) star.alpha = 0.1
      if(star.alpha > 1) star.alpha = 1

      if(star.y < 0) {
        star.y = canvas.height
        star.x = Math.random() * canvas.width
      }
    })

    animationFrameId = requestAnimationFrame(draw)
  }

  draw()

  onUnmounted(() => {
    window.removeEventListener('resize', resize)
    cancelAnimationFrame(animationFrameId)
  })
})
</script>

<template>
  <div class="custom-404">
    <!-- خلفية النجوم -->
    <canvas ref="canvasRef" class="space-canvas"></canvas>
    
    <!-- قمر CSS -->
    <div class="css-moon"></div>
    
    <!-- نيزك يعبر الشاشة -->
    <div class="comet"></div>

    <!-- 1. كوكب زحل بحلقات مثالية (Planet) -->
    <svg viewBox="0 0 200 200" class="planet-svg" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <radialGradient id="planetGrad" cx="30%" cy="30%">
          <stop offset="0%" stop-color="#fbcfe8" />
          <stop offset="100%" stop-color="#db2777" />
        </radialGradient>
        <filter id="glow">
          <feGaussianBlur stdDeviation="3" result="coloredBlur"/>
          <feMerge>
            <feMergeNode in="coloredBlur"/>
            <feMergeNode in="SourceGraphic"/>
          </feMerge>
        </filter>
        <!-- قص الحلقات لنصفين -->
        <clipPath id="frontRingClip">
          <rect x="0" y="100" width="200" height="100" />
        </clipPath>
        <clipPath id="backRingClip">
          <rect x="0" y="0" width="200" height="100" />
        </clipPath>
      </defs>
      
      <!-- تدوير المجموعة بالكامل للحفاظ على محاذاة الحلقات -->
      <g transform="rotate(-20 100 100)">
        <!-- الحلقة الخلفية -->
        <ellipse cx="100" cy="100" rx="90" ry="25" fill="none" stroke="#60a5fa" stroke-width="6" opacity="0.5" clip-path="url(#backRingClip)" />
        
        <!-- جسم الكوكب -->
        <circle cx="100" cy="100" r="45" fill="url(#planetGrad)" filter="url(#glow)" />
        
        <!-- الحلقة الأمامية المتوهجة -->
        <ellipse cx="100" cy="100" rx="90" ry="25" fill="none" stroke="#93c5fd" stroke-width="8" clip-path="url(#frontRingClip)" filter="url(#glow)" />
        <ellipse cx="100" cy="100" rx="90" ry="25" fill="none" stroke="#60a5fa" stroke-width="2" clip-path="url(#frontRingClip)" />
      </g>
    </svg>

    <!-- 2. رائد فضاء -->
    <svg viewBox="0 0 200 250" class="astronaut-svg" xmlns="http://www.w3.org/2000/svg">
      <rect x="45" y="80" width="110" height="100" rx="20" fill="#94a3b8" />
      <path d="M 75 160 Q 60 210 50 230" stroke="#cbd5e1" stroke-width="26" stroke-linecap="round" fill="none" />
      <path d="M 125 160 Q 140 210 150 230" stroke="#cbd5e1" stroke-width="26" stroke-linecap="round" fill="none" />
      <path d="M 50 110 Q 10 130 20 180" stroke="#e2e8f0" stroke-width="22" stroke-linecap="round" fill="none" />
      <path d="M 150 110 Q 190 100 180 150" stroke="#e2e8f0" stroke-width="22" stroke-linecap="round" fill="none" />
      <rect x="55" y="90" width="90" height="85" rx="35" fill="#f8fafc" stroke="#cbd5e1" stroke-width="3" />
      <rect x="75" y="145" width="50" height="12" rx="6" fill="#64748b" />
      <circle cx="85" cy="120" r="6" fill="#ef4444" />
      <circle cx="100" cy="120" r="6" fill="#f59e0b" />
      <circle cx="115" cy="120" r="6" fill="#3b82f6" />
      <circle cx="100" cy="65" r="48" fill="#f8fafc" stroke="#cbd5e1" stroke-width="3" />
      <rect x="65" y="40" width="70" height="45" rx="22.5" fill="#0ea5e9" />
      <path d="M 75 52 Q 100 42 125 52" stroke="#38bdf8" stroke-width="5" stroke-linecap="round" fill="none" />
      <circle cx="115" cy="65" r="3" fill="#bae6fd" />
    </svg>

    <!-- 3. شاشة حاسوب قديمة طافية (تم إصلاح اتجاه النصوص ومقاساتها) -->
    <svg viewBox="0 0 120 120" class="terminal-svg" xmlns="http://www.w3.org/2000/svg">
      <rect x="15" y="20" width="90" height="75" rx="10" fill="#94a3b8" />
      <rect x="25" y="30" width="70" height="55" rx="5" fill="#064e3b" />
      <!-- إصلاح مشكلة اختفاء النص في اتجاه RTL عن طريق إجبار LTR ومحاذاة start -->
      <g style="direction: ltr;" text-anchor="start" font-family="monospace" font-size="10" font-weight="bold" fill="#34d399">
        <text x="30" y="45">QOS></text>
        <text x="30" y="60">ERR 404</text>
        <text x="30" y="75" class="blink-term">_</text>
      </g>
      <circle cx="95" cy="60" r="3" fill="#ef4444" class="term-light" />
      <path d="M 50 95 L 40 115 L 80 115 L 70 95 Z" fill="#64748b" />
      <rect x="30" y="110" width="60" height="5" rx="2" fill="#475569" />
    </svg>

    <!-- 4. روبوت فضاء صغير -->
    <svg viewBox="0 0 100 100" class="robot-svg" xmlns="http://www.w3.org/2000/svg">
      <line x1="50" y1="25" x2="50" y2="10" stroke="#cbd5e1" stroke-width="3" />
      <circle cx="50" cy="10" r="4" fill="#ef4444" class="robot-light" />
      <rect x="30" y="25" width="40" height="35" rx="8" fill="#f8fafc" />
      <rect x="35" y="30" width="30" height="15" rx="5" fill="#0f172a" />
      <circle cx="45" cy="37" r="3" fill="#38bdf8" class="robot-eye" />
      <circle cx="55" cy="37" r="3" fill="#38bdf8" class="robot-eye" />
      <polygon points="40,60 60,60 55,70 45,70" fill="#94a3b8" />
      <polygon points="45,70 55,70 50,90" fill="#f59e0b" class="robot-fire" />
    </svg>

    <!-- 5. صحن طائر (UFO) -->
    <svg viewBox="0 0 200 120" class="ufo-svg" xmlns="http://www.w3.org/2000/svg">
      <path d="M 80 80 L 40 180 L 160 180 L 120 80 Z" fill="rgba(167, 139, 250, 0.15)" />
      <path d="M 50 60 Q 100 10 150 60 Z" fill="#60a5fa" opacity="0.8" />
      <path d="M 65 55 Q 100 25 135 55" stroke="#bae6fd" stroke-width="4" stroke-linecap="round" fill="none" opacity="0.6"/>
      <circle cx="100" cy="45" r="15" fill="#4ade80" />
      <circle cx="93" cy="42" r="3" fill="#0f172a" />
      <circle cx="107" cy="42" r="3" fill="#0f172a" />
      <ellipse cx="100" cy="60" rx="80" ry="20" fill="#94a3b8" />
      <ellipse cx="100" cy="63" rx="80" ry="18" fill="#64748b" />
      <circle cx="40" cy="60" r="5" fill="#ef4444" class="ufo-light" />
      <circle cx="70" cy="65" r="5" fill="#eab308" class="ufo-light" style="animation-delay: 0.3s;" />
      <circle cx="100" cy="67" r="5" fill="#22c55e" class="ufo-light" style="animation-delay: 0.6s;" />
      <circle cx="130" cy="65" r="5" fill="#eab308" class="ufo-light" style="animation-delay: 0.9s;" />
      <circle cx="160" cy="60" r="5" fill="#ef4444" class="ufo-light" style="animation-delay: 1.2s;" />
    </svg>

    <!-- 6. قمر صناعي -->
    <svg viewBox="0 0 150 150" class="satellite-svg" xmlns="http://www.w3.org/2000/svg">
      <rect x="10" y="55" width="45" height="40" fill="#1e40af" stroke="#94a3b8" stroke-width="2" />
      <line x1="25" y1="55" x2="25" y2="95" stroke="#94a3b8" stroke-width="1" />
      <line x1="40" y1="55" x2="40" y2="95" stroke="#94a3b8" stroke-width="1" />
      <line x1="10" y1="75" x2="55" y2="75" stroke="#94a3b8" stroke-width="1" />
      <rect x="95" y="55" width="45" height="40" fill="#1e40af" stroke="#94a3b8" stroke-width="2" />
      <line x1="110" y1="55" x2="110" y2="95" stroke="#94a3b8" stroke-width="1" />
      <line x1="125" y1="55" x2="125" y2="95" stroke="#94a3b8" stroke-width="1" />
      <line x1="95" y1="75" x2="140" y2="75" stroke="#94a3b8" stroke-width="1" />
      <rect x="55" y="70" width="40" height="10" fill="#cbd5e1" />
      <rect x="65" y="50" width="20" height="50" rx="5" fill="#f8fafc" />
      <rect x="68" y="55" width="14" height="40" fill="#94a3b8" />
      <path d="M 60 25 Q 75 10 90 25 L 85 40 L 65 40 Z" fill="#e2e8f0" />
      <line x1="75" y1="20" x2="75" y2="50" stroke="#64748b" stroke-width="3" />
      <circle cx="75" cy="20" r="3" fill="#ef4444" class="sat-light" />
    </svg>

    <div class="content-wrapper">
      <h1 class="glow-404">404</h1>
      <h2 class="error-title">أووبس! يبدو أنك تُهت في فضاء QOS.</h2>
      <p class="error-desc">
        الصفحة التي تبحث عنها غير موجودة في هذه المجرّة.<br>
        العودة إلى المركبة الرئيسية قد تكون فكرة جيدة.
      </p>
      
      <div class="action-buttons">
        <a href="/" class="primary-btn">🚀 العودة إلى الرئيسية</a>
      </div>
    </div>
  </div>
</template>

<style scoped>
.custom-404 {
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: calc(100vh - var(--vp-nav-height));
  text-align: center;
  overflow: hidden;
  background-color: #0b0f19;
}

.space-canvas {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  z-index: 0;
}

/* توزيع العناصر على الشاشة (بمسافات آمنة من المنتصف) */
.css-moon {
  position: absolute;
  top: 8%;
  right: 8%;
  width: 100px;
  height: 100px;
  background: radial-gradient(circle at 30% 30%, #f4f6ff, #c3cbe0);
  border-radius: 50%;
  box-shadow: 0 0 40px rgba(195, 203, 224, 0.4), inset -15px -15px 30px rgba(0,0,0,0.2);
  z-index: 1;
  animation: floatMoon 10s ease-in-out infinite;
}

.planet-svg {
  position: absolute;
  top: 5%;
  left: 5%;
  width: 180px;
  height: auto;
  z-index: 1;
  animation: slowSpin 40s linear infinite;
  opacity: 0.9;
}

.astronaut-svg {
  position: absolute;
  top: 40%;
  left: 10%;
  width: 120px;
  height: auto;
  z-index: 3;
  animation: floatAstronaut 8s ease-in-out infinite;
  filter: drop-shadow(0 10px 15px rgba(0,0,0,0.5));
}

.robot-svg {
  position: absolute;
  top: 25%;
  left: 18%;
  width: 50px;
  height: auto;
  z-index: 4;
  animation: dartRobot 6s ease-in-out infinite;
}

.ufo-svg {
  position: absolute;
  bottom: 8%;
  left: 15%;
  width: 140px;
  height: auto;
  z-index: 2;
  animation: floatUFO 12s ease-in-out infinite;
  filter: drop-shadow(0 15px 20px rgba(96, 165, 250, 0.2));
}

.satellite-svg {
  position: absolute;
  top: 45%;
  right: 8%;
  width: 90px;
  height: auto;
  z-index: 1;
  opacity: 0.7;
  animation: orbitSatellite 20s linear infinite;
  filter: drop-shadow(0 5px 10px rgba(0,0,0,0.6));
}

.terminal-svg {
  position: absolute;
  bottom: 15%;
  right: 15%;
  width: 100px;
  height: auto;
  z-index: 2;
  animation: floatTerminal 12s ease-in-out infinite;
  filter: drop-shadow(0 15px 20px rgba(52, 211, 153, 0.2));
}

.comet {
  position: absolute;
  top: 10%;
  left: -20%;
  width: 150px;
  height: 4px;
  background: linear-gradient(90deg, rgba(255,255,255,0), #fff);
  border-radius: 50%;
  transform: rotate(20deg);
  z-index: 1;
  animation: shootingStar 15s linear infinite;
  animation-delay: 3s;
}

/* Animations */
@keyframes shootingStar {
  0% { left: -20%; top: 10%; opacity: 1; }
  10% { left: 120%; top: 40%; opacity: 0; }
  100% { left: 120%; top: 40%; opacity: 0; }
}
@keyframes slowSpin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}
@keyframes floatAstronaut {
  0%, 100% { transform: translateY(0) rotate(5deg); }
  50% { transform: translateY(-30px) rotate(-5deg); }
}
.blink-term { animation: blinkSat 1s step-end infinite; }
@keyframes floatTerminal {
  0%, 100% { transform: translateY(0) rotate(-15deg); }
  50% { transform: translateY(-40px) rotate(-25deg); }
}
.robot-light { animation: blinkUFO 1s infinite; }
.robot-eye { animation: blinkSat 3s step-end infinite; }
.robot-fire { animation: fireFlicker 0.1s infinite; }
@keyframes fireFlicker {
  0%, 100% { transform: scaleY(1); opacity: 1; }
  50% { transform: scaleY(0.8); opacity: 0.8; }
}
@keyframes dartRobot {
  0%, 100% { transform: translate(0, 0) rotate(10deg); }
  25% { transform: translate(15px, -15px) rotate(20deg); }
  50% { transform: translate(30px, 10px) rotate(5deg); }
  75% { transform: translate(10px, 20px) rotate(-10deg); }
}
.ufo-light { animation: blinkUFO 1.5s infinite; }
@keyframes blinkUFO {
  0%, 100% { opacity: 0.3; }
  50% { opacity: 1; }
}
@keyframes floatUFO {
  0%, 100% { transform: translateY(0) translateX(0) rotate(-2deg); }
  33% { transform: translateY(-20px) translateX(-30px) rotate(3deg); }
  66% { transform: translateY(-40px) translateX(15px) rotate(-4deg); }
}
.sat-light { animation: blinkSat 2s step-end infinite; }
@keyframes blinkSat {
  0%, 100% { opacity: 1; }
  50% { opacity: 0; }
}
@keyframes orbitSatellite {
  0%, 100% { transform: translateY(0) translateX(0) rotate(0deg); }
  25% { transform: translateY(20px) translateX(15px) rotate(15deg); }
  75% { transform: translateY(-20px) translateX(-15px) rotate(-15deg); }
}
@keyframes floatMoon {
  0%, 100% { transform: translateY(0); }
  50% { transform: translateY(15px); }
}

/* Texts and layout */
.content-wrapper {
  position: relative;
  z-index: 10;
  max-width: 800px;
  padding: 3rem;
  animation: floatUp 1s ease-out;
  pointer-events: none;
}

.glow-404 {
  font-size: 10rem;
  line-height: 1;
  margin: 0;
  font-weight: 900;
  color: #fff;
  font-family: 'JetBrains Mono', monospace;
  text-shadow: 
    0 0 10px rgba(255,255,255,0.8), 
    0 0 20px rgba(120,180,255,0.6), 
    0 0 40px rgba(120,180,255,0.4);
}

.error-title {
  font-size: 2.2rem;
  font-weight: 800;
  margin: 1rem 0;
  color: white;
  font-family: 'Cairo', sans-serif;
  border: none;
}

.error-desc {
  font-size: 1.25rem;
  color: #b0c4de;
  line-height: 1.8;
  margin-bottom: 2.5rem;
}

.action-buttons {
  display: flex;
  justify-content: center;
  pointer-events: auto;
}

.primary-btn {
  display: inline-block;
  background: rgba(255, 255, 255, 0.1);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.2);
  color: white !important;
  padding: 1rem 2.5rem;
  font-size: 1.2rem;
  font-weight: 700;
  text-decoration: none !important;
  border-radius: 50px;
  transition: all 0.3s ease;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.2);
}

.primary-btn:hover {
  background: rgba(255, 255, 255, 0.25);
  transform: translateY(-3px);
  border-color: rgba(255, 255, 255, 0.4);
  box-shadow: 0 10px 40px rgba(120, 180, 255, 0.3);
}

@keyframes floatUp {
  from { opacity: 0; transform: translateY(30px); }
  to { opacity: 1; transform: translateY(0); }
}

@media (max-width: 900px) {
  .robot-svg, .satellite-svg, .terminal-svg { display: none; }
  .glow-404 { font-size: 6rem; }
  .error-title { font-size: 1.5rem; }
  .astronaut-svg { width: 90px; top: 15%; left: 5%; }
  .css-moon { width: 60px; height: 60px; top: 5%; right: 5%; }
  .planet-svg { width: 120px; bottom: 5%; left: 5%; top: auto; }
  .ufo-svg { width: 100px; bottom: 5%; right: 5%; left: auto; }
}
</style>
