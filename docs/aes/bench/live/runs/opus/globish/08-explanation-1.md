Your Docker build takes 9 minutes. I read your Dockerfile and found two problems.

**Problem 1: The order of the steps breaks the cache.**

Docker saves the result of each step. This saved result is the "layer cache." On the next build, Docker uses the saved result again if nothing changed. This makes builds fast.

Your Dockerfile runs `COPY . .` before `RUN npm ci`. So when you change any file, Docker sees a change in the `COPY` step. Then it must run every step after it again. This means `npm ci` runs on every build, even when your packages did not change.

**Fix:** Copy only the package files first. Then install. Then copy the rest of the code.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs again only when `package.json` or `package-lock.json` changes.

**Problem 2: Docker sends `node_modules` on every build.**

At the start of each build, Docker sends your project files to the Docker engine. These files are the "build context." You have no `.dockerignore` file. So Docker sends your `node_modules` folder too. This folder is 1.2 GB. Docker sends it on every build, but the build does not need it. `npm ci` installs the packages again inside the image.

**Fix:** Add a file named `.dockerignore` in the same folder as your Dockerfile:

```
node_modules
```

**Expected result**

With both changes, a build after a code-only change should take about 1 to 2 minutes. Please note: I did not measure this. It is an estimate. Please run a build after the changes and check the real time.
