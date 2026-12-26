# nvbase-fetch-curl

Fetches files and asks questions with the `curl` program, behind the traits `Fetcher` and `Asker` of [`nvbase-fetch`](../nvbase-fetch/).

Role: `adapter`. It starts one program per request and no shell.

- The address and the headers go to curl on its standard input, because other users of the machine can read the command line of a program.
- Only `https` is spoken, except with this machine. The settings file of the user is not read, and only the variables for a proxy and for certificates are passed on.
- It follows up to 5 redirects itself.Headers, which can hold a key, go to the first server only, and a redirect cannot lead from the network to this machine or to a bare address.
- A question follows no redirect, and its answer is kept in memory up to a limit.
- curl 7.67 or newer is needed.
- A connection that gives nothing for a minute is ended. A cancel ends the program within a tenth of a second.
- Failures are told in words of our own and never with the output of curl, which can repeat an address.

The rules for limits, resuming and digests are those of `Receiver` in `nvbase-fetch`. The tests run the real program against a small server on this machine.
