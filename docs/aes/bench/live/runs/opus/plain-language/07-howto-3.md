Rotating the staging webhook token takes about 5 minutes. **Revoke the old token only after the health check in step 4 passes.** If you revoke it sooner, the webhook stops working.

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

4. **Check that the webhook works.**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200. If it doesn't, stop here and keep the old token.

5. **Revoke the old token.** Replace `<old-id>` with the old token's ID.
   ```
   acme tokens revoke <old-id>
   ```
