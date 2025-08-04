### Resources 
- About [SMTP](https://mailtrap.io/blog/smtp/#What-is-SMTP) protocol
- [RFC5321](https://www.rfc-editor.org/rfc/rfc5321)
- Default SMTP Port: 587

### DevLog

- Dusan: 2025-08-04
    - Made a basic accept loop. For each connection we spawn a new thread (detaching it) that will serve the client and close the connection when its done. **Next thing we should do is try to parse a simple SMTP client HELO message**.


### TODO

These are some things that will imporve the code quality:

- Handle os signals and gracefully shutdown the server
- Add a logger library for better logging

