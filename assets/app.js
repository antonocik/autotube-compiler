(function () {
  "use strict";

  var STEPS = [
    { num: 1, name: "Research", out: "3 sinyal trending ditemukan" },
    { num: 2, name: "Strategy & Copywriting", out: "judul CTR + 5 scene storyboard" },
    { num: 3, name: "Humanizer", out: "26 pola AI diperiksa" },
    { num: 4, name: "Video Production", out: "voiceover.mp3 + index.html + output.mp4" },
    { num: 5, name: "Publication", out: "Postiz API → YouTube terjadwal" }
  ];

  var running = false;

  function el(id) { return document.getElementById(id); }

  function log(msg, cls) {
    var box = el("log");
    if (!box) return;
    var line = document.createElement("div");
    if (cls) line.className = cls;
    line.textContent = msg;
    box.appendChild(line);
    box.scrollTop = box.scrollHeight;
  }

  function renderPasses(states) {
    var box = el("passes");
    if (!box) return;
    box.innerHTML = "";
    STEPS.forEach(function (s, i) {
      var st = states[i] || "pending";
      var row = document.createElement("div");
      row.className = "pass " + st;
      row.innerHTML =
        '<div class="n">' + s.num + "</div>" +
        '<div class="name">' + s.name + "</div>" +
        '<div class="st">' + st + "</div>";
      box.appendChild(row);
    });
    var done = states.filter(function (s) { return s === "done"; }).length;
    el("fill").style.width = (done / STEPS.length * 100) + "%";
  }

  window.runDemo = function () {
    if (running) return;
    var topic = el("topic").value.trim();
    if (!topic) { alert("Masukkan topik video terlebih dahulu!"); return; }

    running = true;
    var btn = el("run");
    btn.disabled = true;
    btn.textContent = "Memproses...";
    el("log").innerHTML = "";
    el("result").classList.add("hidden");
    el("pubbtn").classList.add("hidden");
    el("preview").innerHTML = '<div class="preview-empty">Rendering video...</div>';

    var states = STEPS.map(function () { return "pending"; });
    renderPasses(states);

    log("$ python ytc.py \"" + topic + "\" --format " + el("format").value +
        " --lang " + el("lang").value + (el("publish").checked ? " --publish" : ""));
    log("Topic: " + topic + " | Build: ./build/" + slug(topic), "warn");
    log("========================================================");

    var i = 0;
    function next() {
      if (i >= STEPS.length) return finish();
      states[i] = "running";
      renderPasses(states);
      log("→ Pass " + STEPS[i].num + ": " + STEPS[i].name + "...");

      (function (idx) {
        setTimeout(function () {
          states[idx] = "done";
          renderPasses(states);
          log("  ✔ " + STEPS[idx].out, "ok");
          i++;
          next();
        }, 480 + Math.random() * 320);
      })(i);
    }
    next();
  };

  function finish() {
    running = false;
    var btn = el("run");
    btn.disabled = false;
    btn.textContent = "🚀 Mulai Kompilasi";

    var topic = el("topic").value.trim();
    log("========================================================");
    log("COMPILATION COMPLETE · 7 artefak", "ok");

    var title = "Ini yang Lalu Terjadi dengan " + topic + "!";
    var format = el("format").value;

    el("preview").innerHTML =
      '<div class="preview-title">' + escapeHtml(title) + "</div>" +
      '<div class="preview-badge">▶ ' + (format === "shorts" ? "9:16 Shorts" : "16:9 Long") +
      " · preview simulasi</div>";

    var published = el("publish").checked;
    el("result").classList.remove("hidden");
    el("result").innerHTML =
      "<div><span class='k'>Judul</span><span>" + escapeHtml(title) + "</span></div>" +
      "<div><span class='k'>Scene</span><span>5</span></div>" +
      "<div><span class='k'>Format</span><span>" + format.toUpperCase() + "</span></div>" +
      "<div><span class='k'>Publish</span><span>" + (published ? "✅ scheduled" : "⏸ skipped") + "</span></div>";

    if (!published) {
      var pb = el("pubbtn");
      pb.classList.remove("hidden");
      pb.dataset.ready = "1";
    }
  }

  window.fakePublish = function () {
    log("→ POST " + "https://api.postiz.com/api/public/v1/posts");
    log("  ✔ 201 Created · video terjadwal di YouTube", "ok");
    var pb = el("pubbtn");
    pb.textContent = "✅ Published";
    pb.disabled = true;
  };

  function slug(s) {
    return s.toLowerCase().replace(/[^\w\s-]/g, "").trim().replace(/[-\s]+/g, "_").slice(0, 50);
  }

  function escapeHtml(s) {
    return String(s).replace(/[&<>"']/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
    });
  }

  window.copyCmd = function (btn) {
    var code = btn.parentNode.querySelector("code").textContent;
    if (navigator.clipboard) {
      navigator.clipboard.writeText(code).then(function () {
        btn.textContent = "Tersalin";
        setTimeout(function () { btn.textContent = "Salin"; }, 1500);
      });
    }
  };

  var REMIX_INSIGHTS = [
    "Ide utama yang sering terlewat saat membahas topik ini",
    "Perubahan kecil yang memberi dampak besar dalam praktiknya",
    "Cara paling sederhana untuk mulai hari ini juga",
    "Kesalahan umum yang membuat hasilnya tidak maksimal",
    "Sudut pandang alternatif yang jarang dibahas kreator lain"
  ];

  function rlog(msg, cls) {
    var box = document.getElementById("rlog");
    var line = document.createElement("div");
    if (cls) line.className = cls;
    line.textContent = msg;
    box.appendChild(line);
    box.scrollTop = box.scrollHeight;
  }

  window.runRemix = function () {
    var url = document.getElementById("source_url").value.trim();
    if (!url) { alert("Masukkan URL video YouTube!"); return; }
    var btn = document.getElementById("runremix");
    btn.disabled = true;
    btn.textContent = "Memproses...";
    document.getElementById("rlog").innerHTML = "";
    document.getElementById("rinsights").innerHTML = "";
    document.getElementById("rfill").style.width = "0%";
    document.getElementById("rfresh").classList.add("hidden");
    document.getElementById("rpreview").innerHTML = '<div class="preview-empty">Menulis ulang naskah...</div>';

    var vid = (url.match(/([0-9A-Za-z_-]{11})/) || ["", "video"])[1];
    rlog("$ python ytc.py --remix \"" + url + "\" --lang " + document.getElementById("rlang").value);
    rlog("PASS 0: Extract YouTube Source...");
    rlog("  ✔ source_id: " + vid, "ok");
    rlog("  ✔ method: youtube_transcript_api (simulasi)", "ok");
    rlog("  ✔ transcript: 1.284 kata diekstrak", "ok");

    rlog("PASS 1: Distil Insights...");
    var box = document.getElementById("rinsights");
    REMIX_INSIGHTS.forEach(function (s, i) {
      var row = document.createElement("div");
      row.className = "pass done";
      row.innerHTML = '<div class="n">' + (i + 1) + '</div><div class="name">' +
        escapeHtml(s) + '</div><div class="st">insight</div>';
      box.appendChild(row);
      rlog("  ✔ insight " + (i + 1) + ": " + s, "ok");
    });

    rlog("PASS 2: Fresh Strategy...");
    var topic = "Topik dari " + vid;
    var title = "Yang Tidak Diketahui tentang " + topic + " — Versi Baru";
    rlog("  ✔ judul baru: " + title, "ok");

    rlog("PASS 3: Humanizer — 26 pola AI diperiksa", "ok");
    rlog("PASS 4: Voiceover + render MP4", "ok");
    rlog("PASS 5: Postiz API (opsional)", "warn");
    rlog("==========================================");
    rlog("REMIX COMPLETE", "ok");

    btn.disabled = false;
    btn.textContent = "♻️ Remix jadi Konten Fresh";

    var freshness = 87 + Math.floor(Math.random() * 9);
    document.getElementById("rfill").style.width = freshness + "%";
    document.getElementById("rfresh").classList.remove("hidden");
    document.getElementById("rfresh").innerHTML =
      "<div><span class='k'>Freshness</span><span>" + freshness + "%</span></div>" +
      "<div><span class='k'>Overlap n-gram</span><span>" + (100 - freshness) + "% (target &lt;15%)</span></div>" +
      "<div><span class='k'>Insight</span><span>5 poin</span></div>";

    document.getElementById("rpreview").innerHTML =
      '<div class="preview-title">' + escapeHtml(title) + "</div>" +
      '<div class="preview-badge">▶ naskah orisinal · ' +
      document.getElementById("rformat").value.toUpperCase() + "</div>";
  };

  renderPasses(STEPS.map(function () { return "pending"; }));
})();
