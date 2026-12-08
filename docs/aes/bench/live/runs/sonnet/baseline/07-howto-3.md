Rotating the staging webhook token takes about 5 minutes.

1. **Create a new token:**
   ```
   acme tokens create --env staging --name webhook
   ```
   Note the ID of the old token so you can revoke it in step 5.

2. **Store it in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook:**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   Pods take 1 to 2 minutes to come back.

4. **Check that it's healthy:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200.

5. **Revoke the old token:**
   ```
   acme tokens revoke <old-id>
   ```
   Only do this after step 4 passes. If you revoke earlier and the new token isn't live yet, the webhook stops working.

If the health check fails, leave the old token active while you investigate.
