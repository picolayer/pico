# Why your Docker build is slow

Your build takes 9 minutes for two reasons. Both are easy to fix.

## 1. Docker reinstalls your packages on every build

Your Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change, even one line of code, breaks Docker's layer cache. Then `npm ci` runs again from scratch.

**Fix:** Copy only the package files first. Install packages. Then copy the rest of your code.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker reuses the `npm ci` layer unless your package files change.

## 2. Docker uploads `node_modules` on every build

You have no `.dockerignore` file. So Docker sends your whole `node_modules` folder (1.2 GB) to the build each time.

**Fix:** Create a `.dockerignore` file in the same folder as your Dockerfile. Add this line:

```
node_modules
```

## Expected result

With both changes, I expect builds that change only code to take 1 to 2 minutes. I have not measured this, so please time a build and tell me what you see.

The first build after the change will still be slow, because the cache starts empty.
