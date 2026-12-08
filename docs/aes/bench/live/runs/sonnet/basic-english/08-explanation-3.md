There are two causes in your Dockerfile.

**1. The cache is lost on every build.**
The Dockerfile has `COPY . .` before `RUN npm ci`. When any file changes, even one line of code, Docker may not keep the layer from the last build. So `npm ci` runs again each time, and that is most of the 9 minutes.

Fix: copy only the package files first, run the install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs again only when the package files change.

**2. There is no `.dockerignore`.**
Without it, Docker sends all of `node_modules` (1.2 GB) to the build as context on every build. That takes time before the build even starts.

Fix: make a file named `.dockerignore` with this in it:

```
node_modules
```

**What to look for:**
With both changes, a build where only code has changed should take about 1 to 2 minutes. I have not measured this, so it is a guess from how the cache works. The first build after the change will still be slow, because the cache has to be made once.

I can make both changes for you if you like.
