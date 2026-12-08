Two things in your Dockerfile make the build slow. It now takes 9 minutes.

**1. The order of the steps.** `COPY . .` comes before `RUN npm ci`. When any one file has a change, Docker may not keep the cache for that layer, so `npm ci` does all its work again on every build. Put the package files in first, then the rest:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, `npm ci` will only go again when the package files have a change.

**2. There is no `.dockerignore`.** Because of this, Docker sends your `node_modules` (1.2 GB) as build context every time. Make a `.dockerignore` file with this in it:

```
node_modules
```

With both changes, a build with only code changes should take 1 to 2 minutes. That is my guess, for I have not put it to the test.
