Replacing the staging webhook token takes about 5 minutes. Do the steps in order.

**Step 1. Create a new token.**

```
acme tokens create --env staging --name webhook
```

Copy the new token. You need it in step 2.

**Step 2. Store the new token.**

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

Replace `<new-token>` with the token from step 1.

**Step 3. Restart the webhook.**

```
kubectl rollout restart deploy/webhook -n staging
```

The pods take 1 to 2 minutes to start again. Wait for them.

**Step 4. Check the webhook.**

```
curl -fsS https://staging.example.com/webhook/health
```

The check must return 200. If it does not, stop. Do not go to step 5.

**Step 5. Revoke the old token.**

```
acme tokens revoke <old-id>
```

Run this only after step 4 passes. If you revoke the old token too early, the webhook stops working.
