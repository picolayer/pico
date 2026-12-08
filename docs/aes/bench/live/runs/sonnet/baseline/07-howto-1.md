Rotating the staging webhook token takes about 5 minutes. Before you start, note the ID of the current token so you can revoke it at the end.

1. **Create a new token:**
   ```
   acme tokens create --env staging --name webhook
   ```

2. **Store it in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook deployment:**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   Pods take 1 to 2 minutes to come back.

4. **Verify it's healthy:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200.

5. **Revoke the old token:**
   ```
   acme tokens revoke <old-id>
   ```
   Only do this after step 4 passes. If you revoke it earlier, the webhook stops working.

If the health check fails in step 4, leave the old token active while you troubleshoot, since it's still your fallback.
