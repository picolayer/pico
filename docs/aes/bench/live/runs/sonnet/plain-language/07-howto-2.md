# Rotate the staging webhook API token

This takes about 5 minutes. Follow the steps in order.

1. **Create a new token.**
   ```
   acme tokens create --env staging --name webhook
   ```

2. **Store the new token** in AWS Secrets Manager.
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook.** The pods take 1 to 2 minutes to come back.
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

4. **Check that it works.** The command must return 200.
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

5. **Revoke the old token.**
   ```
   acme tokens revoke <old-id>
   ```

**Important:** Revoke the old token only after step 4 passes. If you revoke it sooner, the webhook stops working.
