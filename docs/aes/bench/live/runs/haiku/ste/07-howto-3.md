This procedure replaces the API token for the staging webhook. It needs about 5 minutes. Do the steps in the given order.

1. Create the new token:
   `acme tokens create --env staging --name webhook`
2. Store the new token. Replace `<new-token>` with the value from step 1:
   `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. Restart the webhook deployment:
   `kubectl rollout restart deploy/webhook -n staging`
4. Wait 1 to 2 minutes for the pods to start.
5. Check the webhook health:
   `curl -fsS https://staging.example.com/webhook/health`
   The response code must be 200.

Do not revoke the old token before step 5 passes. If you revoke it too early, the webhook fails.

6. Revoke the old token. Replace `<old-id>` with the ID of the old token:
   `acme tokens revoke <old-id>`
