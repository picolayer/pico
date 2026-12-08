Rotating the staging webhook token takes about 5 minutes:

1. **Create a new token:**
   ```
   acme tokens create --env staging --name webhook
   ```
   Note the new token value and the ID of the old token. You need the old ID in step 5.

2. **Store the new token in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook deployment** so the pods pick up the new secret:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods need 1 to 2 minutes to come back.

4. **Verify the webhook works:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This should return 200. If it fails, wait for the rollout to finish (`kubectl rollout status deploy/webhook -n staging`) and try again.

5. **Revoke the old token:**
   ```
   acme tokens revoke <old-id>
   ```
   ⚠️ Run this step only after the health check in step 4 passes. If you revoke the old token first, the webhook stops working.
