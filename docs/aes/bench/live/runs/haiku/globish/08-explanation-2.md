Your build is slow for two main reasons.

**1. The `COPY . .` line runs before `RUN npm ci`.**

Docker saves each step as a layer. It reuses a saved layer only when nothing has changed. Your Dockerfile copies all files first. So when any file changes, Docker runs every later step again. That includes `npm ci`, which installs all packages from the beginning. This takes most of the 9 minutes.

**2. You have no `.dockerignore` file.**

Before each build, Docker sends your project folder to the builder. This is called the build context. Your `node_modules` folder is 1.2 gigabytes, so Docker sends it every time.

**Fix 1: Copy the package files first, install, then copy the rest.**

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs only when `package.json` or `package-lock.json` changes.

**Fix 2: Create a file named `.dockerignore` next to your Dockerfile.**

```
node_modules
```

The image gets its own `node_modules` from `npm ci`. So you do not need to copy your local folder.

**Expected result:** With both fixes, a build after a code-only change should take about 1 to 2 minutes. I have not measured this. Please run a build and check the time.
