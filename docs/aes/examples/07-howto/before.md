Sure! Rotating the API token for the staging webhook is a pretty straightforward process, but there are a few important things to keep in mind to make sure everything goes smoothly.

First, you'll want to generate a new token. You can do this using the acme CLI by running `acme tokens create --env staging --name webhook`. This will give you a new token, which you should copy somewhere safe since you'll need it in the next step.

Once you have the new token, the next thing you'll need to do is update the secret in AWS Secrets Manager. You can do this with the following command: `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`, making sure to replace `<new-token>` with the actual token you generated in the previous step.

After the secret has been updated, you'll need to restart the webhook deployment so that it picks up the new token. This can be done by running `kubectl rollout restart deploy/webhook -n staging`. It's important to note that the pods might take a minute or two to come back up.

Then, it's a good idea to verify that everything is working correctly. You can check the health endpoint with `curl -fsS https://staging.example.com/webhook/health`, and if you get a 200 response, you're good to go!

Finally, don't forget to revoke the old token using `acme tokens revoke <old-id>`. ⚠️ **Important:** make sure you only do this after you've confirmed that the new token is working, otherwise the webhook will stop working!

The whole process should take about 5 minutes. I hope this helps! Let me know if you run into any issues.
