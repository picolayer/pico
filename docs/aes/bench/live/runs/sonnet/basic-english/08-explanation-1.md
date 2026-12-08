Your build takes 9 minutes for two reasons, and both come from the way the Dockerfile is put together.

**1. The order of the steps.** The Dockerfile has `COPY . .` before `RUN npm ci`. Docker keeps a cache for every step, but when any file has a change, the cache for that step and every step after it is no good. So with every small change to your code, `npm ci` goes through from the beginning.

The way to put it right is to copy the package files first, and the rest after:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` will only go again when the package files have a change.

**2. No .dockerignore.** Without this file, Docker sends all of node_modules (1.2 GB) to the build as context every time. Make a file with the name `.dockerignore` and put this line in it:

```
node_modules
```

With the two changes, a build with only code changes should take 1 to 2 minutes. This is not measured, for I have not put it to the test.
