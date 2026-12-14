Your build takes 9 minutes. There are two main causes.

**Problem 1: The step order in your Dockerfile.**

Your Dockerfile runs `COPY . .` before `RUN npm ci`. Docker saves the result of each step. This saved result is called a layer. When one file changes, Docker must run that step again, and every step after it. Any code change makes Docker run `npm ci` again.

**Fix 1:** Copy only the package files first. Then run `npm ci`. Then copy the rest of the code.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs only when your dependencies change.

**Problem 2: No `.dockerignore` file.**

Before the build starts, Docker sends your project folder to the builder. This includes `node_modules`, which is 1.2 GB. Docker sends it on every build.

**Fix 2:** Create a file named `.dockerignore` in the same folder as your Dockerfile. Add this line:

```
node_modules
```

**Expected result:** With both fixes, a build that changes only code should take 1 to 2 minutes. I have not measured this. Please run the build twice and check the time.

Would you like me to make these two changes to your Dockerfile?
