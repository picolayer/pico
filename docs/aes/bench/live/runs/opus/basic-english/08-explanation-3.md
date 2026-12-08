There are two reasons for the slow build (9 minutes).

**1. The order of the steps keeps the cache from being used.**

Your Dockerfile does `COPY . .` before `RUN npm ci`. So a change to any file makes the cache for that layer no good, and `npm ci` goes again on every build, even when no packages have a change.

Put the package files in first, and the rest after:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` will only go again when `package.json` or `package-lock.json` has a change.

**2. Docker sends node_modules with every build.**

There is no `.dockerignore` file, so Docker sends all of `node_modules` (1.2 GB) as build context every time. Make a `.dockerignore` file with this line:

```
node_modules
```

Docker will then keep this out of the build context.

**What to expect**

With these two changes, a build after a change only to code may take 1 to 2 minutes. This is only my view. I have not made a test of it, so do a build and see.
