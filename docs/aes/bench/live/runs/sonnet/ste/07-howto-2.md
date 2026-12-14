To rotate the API token for the staging webhook, do these steps. The task takes about 5 minutes.

1. Create a new token.

   ```
   acme tokens create --env staging --name webhook
   ```

2. Store the new token in AWS Secrets Manager.

   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook deployment.

   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

4. Wait 1 to 2 minutes for the pods to start again.

5. Check the health of the webhook.

   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

6. Make sure that the command returns 200.

**WARNING:** Do not revoke the old token before step 6 passes. If you do, the webhook stops.

7. Revoke the old token.

   ```
   acme tokens revoke <old-id>
   ```
