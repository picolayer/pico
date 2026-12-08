Your build is slow for two reasons. Both are easy to fix.

## Cause 1: Docker reinstalls your packages on every build

Your Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change, even one line of code, makes Docker discard its cached layers from that point on. So `npm ci` runs again every time.

**Fix:** Copy only the package files first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker reuses the cached install step unless your dependencies change.

## Cause 2: Docker uploads node_modules on every build

You have no `.dockerignore` file. Docker sends your whole project folder to the build, including `node_modules`, which is 1.2 GB.

**Fix:** Create a `.dockerignore` file in the project root with this line:

```
node_modules
```

## Expected result

Your build takes 9 minutes now. With both changes, I expect code-only builds to take 1 to 2 minutes. I have not measured this, so treat it as an estimate. The first build after the change will still be slow, because the cache starts empty.

I can make both changes for you if you like.
