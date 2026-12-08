Rotating the staging webhook token takes about 5 minutes. Keep the old token active until the new one passes the health check in step 4. If you revoke it too early, the webhook stops working.

Before you start, write down the ID of the current token. You need it in step 5.

## Steps

1. **Create a new token.**
   ```
   acme tokens create --env staging --name webhook
   ```

2. **Store the new token in AWS Secrets Manager.** Replace `<new-token>` with the token from step 1.
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook so it picks up the new token.**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. **Check that the webhook is healthy.**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200. If it doesn't, stop here and keep the old token active.

5. **Revoke the old token.** Do this only after step 4 passes. Replace `<old-id>` with the ID you wrote down.
   ```
   acme tokens revoke <old-id>
   ```
