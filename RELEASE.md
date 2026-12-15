## bug fix(es)
### daily feed
- fix weird scrolling in most read modal: [f07cd36](https://github.com/sharkthakftw/wikid/commit/f07cd366179243abc8a4d8ee7ccb397fb18470a6)
- invalidate caches when feed data changes: [62dcf0f](https://github.com/sharkthakftw/wikid/commit/62dcf0fefd03a0483e9a26ef7844a98e6bc62dab)
### history
- display history in navigation order: [18d10fc](https://github.com/sharkthakftw/wikid/commit/18d10fcbd89e1cfcbe486c803b01423011dfdd00)
- prevent history trail from exceeding terminal width: [4132836](https://github.com/sharkthakftw/wikid/commit/4132836cb85dd70951752ca1b799c3c9c9768468)
### marks
- remap positions after article reflow: [f0d655d](https://github.com/sharkthakftw/wikid/commit/f0d655d9ebabc1ce92a3cffb0c0ff8de406fa17e)
- prevent multiple panes of the same article from overwriting each other's marks: [4400f14](https://github.com/sharkthakftw/wikid/commit/4400f14a1e20dc5ef8de39879f3891fec360674b)
## performance improvement(s)
### daily feed
- prevent reconstructing entries on every frame or keypress in daily feed: [d32ad16](https://github.com/sharkthakftw/wikid/commit/d32ad167a6de0d128c338c90ddd03017a04b3dea)
- prevent deep cloning daily feed modal on every keypress: [209a284](https://github.com/sharkthakftw/wikid/commit/209a28470c62ece4ba60bcc4c3bebbcd9e0a0256)
### graphics
- eliminate linear scans for pending image decodes: [511b4d2](https://github.com/sharkthakftw/wikid/commit/511b4d2bd5062b20058e6ccb1bc5c6cdae86b7b7)
- restrict article image processing to viewport: [b428ac0](https://github.com/sharkthakftw/wikid/commit/b428ac03de1cf5fe64878c08819c400e2b479ed9)
- reuse image cache lookups within each pane render: [e404739](https://github.com/sharkthakftw/wikid/commit/e404739431b7aa987be68aa7e4c292d735d9c02b)
- prevent cloning of halfblock images into every pane: [103d805](https://github.com/sharkthakftw/wikid/commit/103d8054045009382e4099c1c3a5d4ad294c3383)
### parser
- assert link order instead of sorting: [b62e8dc](https://github.com/sharkthakftw/wikid/commit/b62e8dc414f080abc69387db764edc6397f04d91)
### search
- count wrapped lines without allocating strings: [01e69be](https://github.com/sharkthakftw/wikid/commit/01e69beb8a1e12afca3b1845cf9281d14f7511fc)
- scan article spans once when indexing local matches: [fa05a37](https://github.com/sharkthakftw/wikid/commit/fa05a37989961baf9dfbaf36b31225ef641e8051)
- scan highlight intervals in order: [0a65aa7](https://github.com/sharkthakftw/wikid/commit/0a65aa77f00a103dba3039c0b68f9198365dde78)
### tables
- group row-spanning links by source line: [c0c59f6](https://github.com/sharkthakftw/wikid/commit/c0c59f6c4b98efb4f65a58b3387370c5c7747b72)
