const { defineConfig } = require("@playwright/test");
const remote = process.env.SUSPECT_SITE;
const windows = process.platform === "win32";

module.exports = defineConfig({
  testMatch:"site.spec.js",
  timeout: 50000,
  expect: { timeout: 9000 },
  use: {
    baseURL: remote || "http://127.0.0.1:4173/Suspect/",
    channel: windows ? "msedge" : "chrome",
    locale: "en-US",
    reducedMotion: "reduce",
    viewport: {width: 1440, height: 900},
    actionTimeout: 8000
  },
  webServer: remote ? undefined : {
    command: (windows ? "python" : "python3") + " -I -B serve.py",
    url: "http://127.0.0.1:4173/Suspect/",
    stderr:"ignore"
  }
});
