Your build is slow for two reasons, and both are easy to fix.

## Cause 1: The Dockerfile copies all files before it installs packages

The Dockerfile runs `COPY . .` before `RUN npm ci`. When any file changes, Docker discards the cached layer and runs `npm ci` again. This happens on every build, even when you only change source code.

**Fix:** Copy the package files first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker reuses the `npm ci` layer unless your dependencies change.

## Cause 2: There is no .dockerignore file

Without a `.dockerignore` file, Docker uploads your whole project folder as build context. That includes `node_modules`, which is 1.2 GB. Docker uploads it on every build.

**Fix:** Create a `.dockerignore` file in the project root with this line:

```
node_modules
```

## Expected result

Your build now takes 9 minutes. With both changes, I expect builds that change only code to take 1 to 2 minutes. I have not measured this, so treat it as an estimate. The first build after the change will still be slow, because it must fill the cache.

I can make both changes for you if you want.
