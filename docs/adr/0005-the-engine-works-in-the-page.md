# 5. The engine works in the page

## The question

Where are the pictures looked at?

## Compared

| Way | For | Against |
| --- | --- | --- |
| On a server | Any language and any size | A minute of film is 100 MB of somebody's mobile data, and films of children in a street would leave their phone |
| An app from a shop | The camera's slow motion can be used live | Two apps, two shops, and 25 dollars or more. Nobody installs an app to try something |
| TypeScript in the page | One language | The search alone tries millions of positions |
| Rust as WebAssembly in the page | Quick, the same code in the tests, and nothing leaves the phone | A page gets 30 or 60 pictures a second, not 240 |

## Decided

Rust as WebAssembly, in a worker. The engine is 380 kB.

For slow motion, a film from the phone's own camera can be opened. It goes the same way through the engine, picture by picture.

The built engine is in the repository, because the host of the website has no Rust.
