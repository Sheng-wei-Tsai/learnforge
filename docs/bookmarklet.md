# 1-Click Browser Bookmarklet for Video Course Platforms

Works on **FrontendMasters, Boot.dev, JS Mastery, Scrimba, Zero To Mastery, Low Level Academy, CodingGopher, and DesignCourse** without scraping or violating platform ToS.

## Setup (30 Seconds)

1. Start the local-only capture endpoint:
   ```bash
   cargo run -p learnforge-cli -- capture-server
   ```
2. Create a new bookmark in Chrome / Arc / Safari named **`+ LearnForge`** and paste this into the URL field:

```javascript
javascript:(()=>{const note=prompt("LearnForge 30s Feynman Takeaway (optional):");fetch("http://127.0.0.1:4789/api/lesson",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({title:document.title,url:location.href,note:note||""})}).then(r=>r.json()).then(d=>alert(d.ok?`Logged ${d.platform} (${d.completed}/${d.total}) +30 XP!`:`Error: ${d.error}`)).catch(()=>alert("Start `learnforge capture-server` first!"))})();
```

3. Whenever you finish a video lesson, click **`+ LearnForge`**:
   - Automatically detects the platform from URL, increments course progress, saves your resume link, awards **+30 XP**, and drops your Feynman note into `~/workspace/brain/raw/` for Day 3 / Day 7 FSRS review!
