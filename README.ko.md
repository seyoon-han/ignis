<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-ko-dark.jpg">
    <img src="docs/assets/banner-ko-light.jpg" alt="Ignis. 웹 기술로 게임을 만들고, 독립 실행 프로그램으로 출시하세요.">
  </picture>
</h1>

[English](README.md) | **한국어**

코딩 에이전트는 이미 JavaScript로 게임 하나를 통째로 만들 수 있습니다. Ignis(이그니스) 프로젝트는 그 폴더를 Windows와 macOS 프로그램으로 바꿔 줍니다. 창과 아이콘, 세이브 데이터까지 갖춘 독립 실행 프로그램입니다.

<a href="docs/assets/app.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero.jpg"><source type="image/avif" srcset="docs/assets/app.avif"><img src="docs/assets/app.webp" width="100%" alt="Windows 바탕 화면에서 &quot;Trollvei 84&quot; 아이콘을 두 번 클릭하면 랠리 게임이 자기 창으로 열린다. 제목 표시줄에는 게임 이름이, 작업 표시줄에는 게임 아이콘이 있다. 차가 비에 젖은 가을 숲길을 달리고, 화면은 창에서 전체 화면으로, 운전석 시점에서 뒤쪽 시점으로 바뀐다. 마지막에 창을 닫으면 빈 바탕 화면이 남는다."></picture></a>

<sub>[Matthew Abides](https://x.com/matthewabides)의 [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench). Claude Opus로 만든 게임을 Ignis로 Windows 프로그램으로 만들어 실행했습니다. NVIDIA L40S가 달린 임대 Windows 컴퓨터의 화면을 녹화한 영상입니다. 소리와 기다리는 시간, 주행 일부는 잘라 냈고, 마우스와 키는 스크립트가 움직입니다([영상 내려받기](https://github.com/seyoon-han/ignis/raw/main/docs/assets/app.mp4)). 게임은 저희 작품이 아니라 제작자의 작품입니다([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).</sub>

한 사람이 코딩 에이전트와 함께 브라우저용으로 만들어 2026년 12월 22일에 공개한 게임입니다. 제작자는 [이렇게 설명합니다](https://github.com/matthewthedude/rallybench#how-it-was-made)(번역).

> 여기 있는 모든 것은 Anthropic의 AI 모델 Claude Opus가 Claude Code에서 Matthew Abides의 지시를 받아 만들었습니다. 영상, 렌더러, 물리, 사운드, 메뉴의 글자까지 전부입니다. 게임 엔진은 쓰지 않았습니다.

저희는 게임 파일을 하나도 고치지 않았습니다. 영상 속 프로그램은 `ignis build`로 만들었습니다. 제작자는 Ignis 프로젝트에 참여하지 않았고, 이 프로젝트를 추천한 것도 아닙니다.

**[브라우저에서 바로 플레이하기](https://rallybenchbymatthewabides.xyz)** (제작자의 페이지) 또는 **[직접 프로그램으로 만들어 보기](examples/rallybench/)** (영어)

<a href="docs/assets/person-moving.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/person.jpg"><source type="image/avif" srcset="docs/assets/person-moving.avif"><img src="docs/assets/person-moving.webp" width="100%" alt="짙은 곱슬머리에 주근깨가 있고 회색 니트를 입은 디지털 휴먼. 창에서 드는 따뜻한 빛을 받으며, 옆을 보던 고개를 이쪽으로 돌리고 눈을 두 번 깜빡인다. 곱슬머리가 따라 흔들린다."></picture></a>

<sub>저희 브라우저의 시험 빌드에서 렌더링한 디지털 휴먼입니다([1440p 영상 내려받기](https://github.com/seyoon-han/ignis/raw/main/docs/assets/person-moving.mp4), 7 MB). 페이지가 그린 프레임을 한 장씩 그대로 저장했습니다. RTX 5090에서 실시간으로 실행했을 때는 시작 직후 한 번 짧게 멈춘 뒤 2560×1440에서 초당 60프레임을 유지했습니다. 아직 실험이라서 DLSS 5도, 피부와 눈, 머리카락을 그리는 코드도 이 프리뷰에는 없습니다.</sub>

> [!IMPORTANT]
> **아직 프리뷰 단계입니다.** 게임을 만들어 Chrome에서 실행하는 데는 몇 분이면 됩니다. 프로그램으로 만들려면 저희 런타임이 필요한데, 공식 배포 파일이 아직 없어 소스에서 한 번 직접 빌드해야 합니다(디스크 약 100 GB, 메모리 32 GB, 몇 시간). 런타임은 아직 자동으로 업데이트되지 않고 피싱 사이트도 경고하지 않습니다. 게임 용도로만 쓰고, 평소 브라우저로는 쓰지 마세요.

계속 키워 가고 있는 프로젝트이고, 함께 만들어 갈 분을 찾고 있습니다. [함께할 분을 찾습니다](#함께할-분을-찾습니다)를 봐 주세요.

## 왜 웹인가

코딩 에이전트는 이미 three.js로 게임을 통째로 만듭니다. 대형 엔진은 사람이 에디터에서 손으로 작업하는 방식에 맞춰 만들어졌고, 에이전트가 코드를 쓰는 작은 팀에게는 그 대부분이 필요하지 않습니다. 이런 팀에게 없는 것은 마지막 단계, 즉 폴더를 출시할 수 있는 형태로 바꾸는 방법입니다. Ignis 프로젝트가 하는 일이 바로 그것입니다. 중소 스튜디오와 1인 개발자를 위해 만들고 있습니다.

저희가 직접 작업하면서 얻은 생각이고, 근거는 누구나 확인할 수 있습니다.

- 게임 전체가 폴더 하나에 든 텍스트이고, 모델과 사운드가 그 옆에 있습니다. 에이전트가 전부 읽고 고칠 수 있습니다.
- 파일을 저장하면 실행 중인 게임이 바로 다시 로드됩니다.
- 에이전트가 [직접](#에이전트가-직접-플레이하며-테스트합니다) 게임을 켜고, 화면을 보고, 키를 누르고, 오류를 읽습니다.
- 라이브러리는 자유롭게 고르면 됩니다. three.js, Babylon.js, PlayCanvas, 저희 키트 모두 가능하고, 라이브러리 없이 만들어도 됩니다.
- 폴더 하나로 웹, Windows, macOS를 모두 지원합니다. 플랫폼별 코드를 따로 관리하지 않아도 됩니다.
- BSD 라이선스로 무료이고, 매출에서 떼어 가는 것도 없습니다. 게임은 평범한 웹 폴더 그대로라 언제든 다른 곳으로 가져갈 수 있습니다.

## Chrome에서 시작하기

[Rust](https://rustup.rs)와 Rust가 요구하는 컴파일러 도구, Chrome이 필요합니다. 이 저장소를 받은 폴더에서 실행하세요. 내려받는 크기는 약 235 MB이고, 대부분이 랠리 게임입니다.

```sh
cargo install --locked --path tool/build --bin ignis
ignis new my-game
ignis run my-game --browser "/Applications/Google Chrome.app"
```

Windows에서는 브라우저 경로로 `"C:\Program Files\Google\Chrome\Application\chrome.exe"`를 넣습니다. 걸어 다닐 수 있는 작은 3D 장면이 열립니다. `my-game/web/game.js`를 고쳐 저장하면 바로 다시 로드되고, 오류는 터미널에 표시됩니다. 이 폴더에서 에이전트에게 만들고 싶은 게임을 설명해도 됩니다.

프로그램으로 만드는 단계부터는 런타임이 필요합니다. Chromium에 [저희 패치](docs/PATCHES.md)를 적용해 빌드하며, [`browser/build`](browser/README.md)에 명령 하나로 준비해 두었습니다. 빈 폴더에서 시작해 끝까지 빌드해 본 것은 한 번입니다. Linux에서 Windows용으로 빌드했고, CPU 스레드 96개로 20분이 걸렸습니다. 일반 PC라면 몇 시간은 예상해야 합니다. Windows와 Mac에서는 아직 끝까지 해 보지 않았으니, 막히는 곳이 있으면 알려 주세요. 빌드가 끝나면 [첫 한 시간](docs/START.md) 문서를 따라 게임 설치까지 해 볼 수 있습니다.

## 에이전트가 직접 플레이하며 테스트합니다

`ignis-mcp`는 Model Context Protocol용 작은 서버입니다. 에이전트는 이 서버를 통해 Chrome이나 Ignis 런타임에서 게임을 열고, 스크린샷을 찍고, 키를 누르고, 포인터 락 상태의 마우스와 게임패드를 조작하고, 콘솔을 읽습니다. 프레임 하나를 열어 패스, 드로 콜, 셰이더도 확인할 수 있습니다. 지금 Windows와 macOS에서 동작합니다.

실제로 이렇게 작업했습니다. 에이전트에게 시작 프로젝트를 담으로 둘러싸인 저녁 정원으로 바꾸고, 플레이어가 다가가면 등불이 켜지게 해 달라고 했습니다. 에이전트는 코드를 쓰고 게임을 연 다음, 키를 눌러 첫 번째 등불까지 걸어갔습니다. 직접 찍은 스크린샷에서 저녁이 너무 밝고 길에 깔린 돌판이 서로 겹친 것을 보고 둘 다 고쳤습니다. 이어서 나머지 등불까지 걸어가 화면에서 `lamps 5 of 5`를 확인하고, `ignis build`로 macOS 프로그램을 만들었습니다. [전체 기록](docs/agent-session.txt)(영어).

서버는 직접 켜기 전까지 꺼져 있습니다. 에이전트마다 토큰이 따로 있고 자기 탭만 볼 수 있으며, 완성해서 서명한 게임은 들여다볼 수 없습니다. macOS에서 115개, Windows에서 110개 항목을 통과했고, 악의적인 페이지를 이용한 공격 19가지는 모두 막았습니다. [설정 방법](mcp/README.md)(영어).

## 네이티브 빌드와 비교해 웹게임에 없는 것

| 부족한 점 | 해결 방법 | 상태 |
|---|---|---|
| 누구나 파일을 바꿀 수 있음 | 파일을 서명된 패키지 하나로 묶습니다. 게임의 모든 부분을 처음 쓰기 전에 확인하며, 실행 중에도 마찬가지입니다. 파일을 읽는 것까지 막지는 않습니다. | 사용 가능 |
| 브라우저 탭 안에서만 실행됨 | 자체 창과 아이콘, 이름을 가진 Windows와 macOS 프로그램을 만듭니다. | 사용 가능 |
| 브라우저 데이터를 지우면 세이브도 사라짐 | 프로그램마다 데이터 폴더를 따로 씁니다. 새 버전이 나와도 세이브가 유지됩니다. 잠긴 파일, 손상된 파일, 가득 찬 디스크로 96가지 상황을 만들어 시험했고, 런타임이 지운 세이브는 없었습니다. | 사용 가능 |
| 업로드할 때마다 플레이 중인 게임이 바뀜 | Ignis 런타임이 있는 플레이어에게는 게임을 버전 단위로 설치합니다. 파일 전체를 먼저 확인하고, 새 버전이 손상됐으면 이전 버전으로 되돌립니다. 실제 창으로 Windows에서 53개, macOS에서 47개 항목을 확인했습니다. | 사용 가능 |
| 하드웨어 레이 트레이싱과 업스케일러가 없음 | 둘 다 WebGPU에 추가했습니다. 셰이더에서 레이 쿼리를 쓰고, DLSS나 MetalFX는 호출 한 번으로 씁니다. | 사용 가능, [시험한 그래픽 카드는 적음](#그래픽) |
| 셰이더를 컴파일하는 동안 빈 화면 | 키트가 단순한 조명으로 먼저 그리고, 준비가 끝나면 한 번에 전환합니다. | 사용 가능 |
| 스토어에 올릴 방법이 없음 | Steam 업로드에 필요한 폴더와 스크립트를 만듭니다. | 개발 중. [실제 계정으로는 아직 시험하지 않음](#스토어) |
| Steam 로그인, 오버레이, 도전 과제 없음 | 아직 없습니다. | 예정 |
| 서버를 직접 만들지 않으면 멀티플레이 불가 | 웹게임용 멀티플레이 방 | 개발 중, [비공개](#멀티플레이와-보안-모듈) |
| 안티치트 없음 | 선택해서 쓰는 보안 모듈 | 개발 중, [비공개](#멀티플레이와-보안-모듈) |

*사용 가능*은 코드가 이 저장소에 있고 저희 테스트를 통과했다는 뜻입니다. 일부 테스트는 아직 저희 장비에서만 돌아갑니다. 프로그램, 설치형 게임, 레이 쿼리, 업스케일러에는 런타임이 필요합니다. *개발 중*은 코드는 있지만 프리뷰에 없거나 아직 검증이 끝나지 않은 것, *예정*은 코드가 아직 없는 것입니다.

## Electron을 쓰면 되지 않나요?

웹 페이지에 창만 씌우면 되거나 이번 달 안에 Steam 도전 과제가 필요하다면 Electron을 쓰세요. 성숙한 도구이고 필요한 플러그인도 있습니다.

Ignis 프로젝트는 브라우저 엔진 자체를 고칩니다. 셰이더에서 하드웨어 레이 쿼리를 쓸 수 있고, WebGPU에서 DLSS나 MetalFX를 호출 한 번으로 씁니다. 위 표의 나머지는 직접 조립할 수도 있습니다. 여기서는 명령 하나가 패키지를 서명하고, 데이터 폴더를 따로 만들고, 개발자 도구를 닫아 줍니다. 개발하는 동안에는 에이전트가 게임을 직접 플레이할 수 있습니다. 대신 지금은 런타임을 직접 빌드해야 합니다.

## 독립 실행 프로그램

```sh
ignis build my-game
```

두 가지가 나옵니다. 하나는 런타임이 들어 있는 프로그램이고, 다른 하나는 이미 Ignis 런타임을 설치한 플레이어를 위한 작은 파일입니다. x64 Windows(Windows Server, 그래픽은 Windows 11에서도)와 macOS 27을 쓰는 Apple silicon Mac에서 시험했습니다.

폴더 하나로 두 가지를 만듭니다. 맨 위의 랠리 게임은 브라우저만 있으면 누구나 열 수 있는 [웹 페이지](https://rallybenchbymatthewabides.xyz)이고, 같은 파일로 만든 Windows 프로그램은 자체 창과 아이콘이 있으며 작업 표시줄에도 따로 표시됩니다. [만드는 방법](examples/rallybench/)(영어).

**패키지 서명이 막아 주는 것.** 게임 파일은 개발자만 가진 키로 서명됩니다. 런처는 시작할 때 런타임을 확인합니다. 런타임은 게임의 각 부분을 처음 쓰기 전에 확인하고, 바뀐 부분이 있으면 게임을 끝냅니다. 주소창, 개발자 도구, 확장 프로그램은 없습니다. 일반 앱 창에서는 통하는 시작 옵션과 환경 변수, 정책을 시스템마다 25가지씩 시험했고, 서명된 게임에는 하나도 통하지 않았습니다. 게임은 개발자가 지정한 서버에만 접속합니다(WebRTC는 이 목록의 제한을 받지 않습니다).

**막아 주지 못하는 것.** 파일을 숨겨 주지는 않습니다. 프로그램을 가진 사람은 파일을 읽을 수 있습니다. 각 부분은 처음 쓰기 전에 한 번만 확인하고, 메모리는 확인하지 않습니다. 컴퓨터의 주인은 플레이어이므로 점수, 재화, 아이템처럼 중요한 판단은 서버에서 하세요.

브라우저 엔진이 들어 있어 용량이 큽니다. 설치 후 Windows에서 약 600 MB, macOS에서 약 380 MB입니다. Windows 프로그램은 Windows에서, macOS 프로그램은 Mac에서 빌드하고, 둘 다 본인의 인증서로 서명해야 합니다. 프로그램에 들어간 엔진은 다시 빌드하기 전까지 그대로입니다. [버전, 세이브, 서명](docs/PACKAGING.md)(영어).

<img src="docs/assets/updates.png" alt="안내 창 세 개. Lamp Hunt를 1에서 2로 업데이트할지 묻는 창, Field Lamp 23 버전이 손상되어 세이브와 함께 22 버전으로 되돌렸다는 창, Broken Lamp를 시작하지 못했으니 다시 시도할지 묻는 창">

<sub>설치형 게임을 하는 플레이어가 Windows에서 보는 창입니다. 새 버전이 나왔을 때, 받은 버전이 손상됐을 때, 게임이 시작되지 않을 때 나타납니다. 독립 실행 프로그램은 개발자나 스토어가 업데이트합니다.</sub>

### 꼭 Ignis의 네트워크 기능을 써야 하나요?

아닙니다. `fetch`, `WebSocket`, WebRTC는 일반 브라우저에서처럼 동작합니다. 완성된 게임에서 `fetch`와 `WebSocket`은 `ignis.game.json`에 적은 서버에 접속하고, WebRTC는 이 목록의 제한을 받지 않습니다. 저희 멀티플레이 방과 보안 모듈은 원하는 게임만 골라 쓰는 별도 기능입니다.

### 게임이 온라인에서 데이터를 불러올 수 있나요, 아니면 전부 안에 넣어야 하나요?

불러올 수 있습니다. 코드는 프로그램 안에 들어 있고 변조 여부를 확인합니다. 모델, 텍스처, 음악, 데이터는 목록에 적은 서버에서 받아도 됩니다. 그 서버가 접근을 허용해야 하고(CORS), 서버에서 받은 파일은 서명으로 확인하지 않습니다. 플레이어에게는 게임만 보입니다. 주소창도, 탭도, 개발자 도구도 없습니다.

게임 코드 자체를 서버에서 불러오는 기능은 아직 없습니다. [그 밖에 서명된 게임에서 할 수 없는 것](docs/PACKAGING.md#what-a-sealed-game-cannot-do)(영어).

### three.js로 만든 게임

만든 폴더를 그대로 `ignis build`에 넘기면 됩니다. import map을 쓰는 페이지는 번들러가 필요 없고, Vite가 만든 폴더도 됩니다. three.js 공식 예제(r181)를 한 줄도 고치지 않고 패키징해 봤습니다. 애드온, Draco 모델, KTX2 텍스처와 Meshopt 지오메트리, `WebGPURenderer`를 쓰는 예제가 하나씩입니다. 여기에 Vite 빌드와 다른 import map 두 가지를 더해 모두 7개입니다. 프로그램으로 만들면 정상적으로 실행되고, 화면이 나오며, 저장한 데이터는 다음 버전에서도 유지됩니다. 네트워크를 차단한 Windows에서 77개, macOS에서 63개 항목을 확인했습니다.

- import map이 다른 서버를 가리키면 빌드가 멈추고 이유를 알려 줍니다. 이때는 `--fetch`를 붙이세요. 스크립트를 한 번만 내려받아 프로그램에 넣고, 파일마다 해시를 기록합니다. 스크립트만 내려받으므로 디코더는 폴더에 직접 넣어야 합니다. 모델과 텍스처도 목록에 적은 서버에서 받지 않는다면 폴더에 넣으세요.
- `MeshoptDecoder.useWorkers()`처럼 텍스트로 워커를 만드는 기능은 서명된 게임에서 동작하지 않습니다. 이 호출은 빼 주세요.

레이 트레이싱과 업스케일러가 자동으로 적용되지는 않습니다. 직접 작성한 WebGPU 코드에서 호출하거나 저희 키트로 그려야 합니다. three.js용 어댑터를 만들어 주실 분을 [찾고 있습니다](CONTRIBUTING.md#where-we-look-for-people).

### 다른 엔진으로 만든 게임

지금 쓰는 엔진의 네이티브 빌드로 충분하다면 그대로 쓰세요. Ignis 프로젝트는 웹으로만 나와 있는 게임, 그리고 앞으로 만들 게임을 위한 것입니다.

| 엔진 | 패키징해 본 웹 빌드 |
|---|---|
| Unity | 압축 없음, Gzip, Gzip과 fallback, Brotli, PWA 템플릿, WebGPU |
| Godot 4 | 스레드 사용, 스레드 미사용, PWA |
| three.js, PlayCanvas | Vite |
| Babylon.js | webpack |

이 12개는 `ignis build` 외에 다른 단계 없이 패키징했습니다. Unity의 Gzip, Brotli, PWA, WebGPU는 공개된 빌드에서 몇 줄을 먼저 고쳤습니다. 프로그램으로 만들면 정상적으로 실행되고, 화면이 나오며, 저장한 데이터는 다음 버전에서도 유지됩니다. 네트워크를 차단한 Windows에서 142개, macOS에서 118개 항목을 확인했습니다. 일반 웹 페이지로는 엔진 10종의 공개 데모 45개가 두 시스템의 런타임에서 돌아갔습니다. Unreal Engine과 Construct, 그리고 위 빌드에서 실제 게임패드를 쓰는 것은 아직 시험하지 않았습니다.

## 스토어

`ignis build my-game --channel steam`을 실행하면 업로드 폴더와 `app_build.vdf`, 디포 스크립트가 만들어집니다. 처음 실행할 때는 아무것도 업로드되지 않도록 설정되어 있습니다. 실제 Steam 계정으로는 아직 시험하지 않았습니다. Steam에 등록한 앱이 있고 함께 시험해 보고 싶다면 [알려 주세요](CONTRIBUTING.md#game-developers). Steam 로그인과 오버레이, 도전 과제는 그다음에 할 일입니다. 다른 스토어에는 Windows는 일반 폴더, macOS는 `.app`을 올리면 됩니다.

## 멀티플레이와 보안 모듈

**멀티플레이.** 서버를 직접 만들지 않고 웹게임에 멀티플레이 방을 추가하는 기능입니다. 개발 중이며 프리뷰에는 없습니다.

**보안 모듈(안티치트).** 게임 개발자와 플레이어를 치트로부터 지키기 위한 별도의 선택형 모듈입니다. 세부 내용이 알려지면 공격자에게 도움이 되므로, 선별한 인원이 비공개로 개발합니다. 이 모듈도 프리뷰에는 없습니다. 플레이어의 컴퓨터에서 도는 프로그램으로 모든 치트를 막을 수는 없습니다. 이 모듈도, 다른 어떤 프로그램도 마찬가지이므로 중요한 판단은 게임 서버에서 해야 합니다.

이 두 가지를 빼면 모두 공개이고, 게임은 이 두 가지 없이도 돌아갑니다.

보안 작업에는 OpenAI와 Anthropic의 보안 특화 모델을 활용할 계획입니다. 저희의 계획일 뿐이며, 두 회사는 이 프로젝트에 참여하지 않습니다. 방어 경험이 있는 분을 찾습니다. 이 분야에 자신 있는 분이라면 꼭 이야기를 나눠 보고 싶습니다. [참여 방법](CONTRIBUTING.md#the-private-security-work)(영어).

## 그래픽

<img src="docs/assets/room.jpg" alt="햇빛이 드는 방. 나무 탁자 위에 대리석 흉상, 책, 카메라, 안경, 과일 그릇이 놓여 있다">

<sub>Mac의 일반 Chrome 159에서 키트가 패스 트레이싱으로 그린 화면입니다. 모델, 텍스처, 하늘은 Poly Haven 에셋입니다.</sub>

키트는 JavaScript 모듈과 셰이더로 되어 있습니다. 빌드 단계도, 의존하는 패키지도 없습니다. 반드시 써야 하는 것은 아닙니다.

```js
import { createKit, quat } from './kit/index.js';
const kit = await createKit({ canvas, quality: 'auto' });  // 브라우저와 그래픽 카드를 확인합니다
const world = await kit.load('level.glb');                 // glTF 2.0
const crate = world.add('crate', { rotation: quat.fromAxisAngle([0, 1, 0], 1), scale: 1.2 });
kit.sky = { hdr: 'sky.hdr', sun: { direction: [-0.5, -0.6, -0.4], strength: 1 } };
kit.camera.set({ position: [0, 1.7, 5], target: [0, 1, 0], fov: 60 });
function tick(t) {
  crate.position = [Math.sin(t / 1000), 0, 2]; kit.frame(1 / 60); requestAnimationFrame(tick);
}
requestAnimationFrame(tick);
```

하드웨어 레이 쿼리와 업스케일러는 런타임에서, 그것도 게임에만 제공됩니다. 없는 환경에서는 키트가 다른 방법으로 그리기 때문에, 같은 파일이 WebGPU를 지원하는 브라우저에서도 돌아갑니다. 키트는 Chrome 159에서 시험했습니다. Safari, Edge, Firefox는 [아직 비어 있는 과제](CONTRIBUTING.md#first-tasks)입니다.

| 기술 | 환경 | 상태 |
|---|---|---|
| 직접 작성한 WGSL 셰이더의 레이 쿼리 | 런타임, Windows와 macOS | 사용 가능 |
| DLSS 슈퍼 레졸루션과 레이 리컨스트럭션(SDK 310.9.16) | 런타임, Windows의 NVIDIA RTX | 사용 가능 |
| MetalFX 업스케일러(macOS 14.4부터)와 디노이저(macOS 26부터). macOS 27에서 시험 | 런타임, Apple silicon | 사용 가능 |
| FSR 3.1.6 | 런타임, Windows의 다른 그래픽 카드 | 개발 중. 동작하지만 AMD나 Intel 카드에서는 시험하지 못함 |
| 패스 트레이싱 조명. 컴퓨트 셰이더 또는 그래픽 카드의 레이 트레이싱 하드웨어 사용 | WebGPU, 하드웨어 방식은 런타임 | 사용 가능 |
| 디스턴스 필드 조명. 레이를 충분히 쏘지 못하는 그래픽 카드용 | WebGPU | 사용 가능 |
| 래스터. 태양과 램프 그림자, 라이트 프로브 그리드 | WebGPU | 사용 가능 |
| 자체 디노이저와 템포럴 업스케일러 | WebGPU | 사용 가능 |
| 스캔 메시용 클러스터 LOD. 복사본까지 모두 세어 삼각형 20억 개로 시험 | WebGPU | 사용 가능 |
| 스키닝 캐릭터, 블렌드 셰이프, 애니메이션 블렌딩, 파티클, 유리, 컷아웃 | WebGPU | 사용 가능 |
| 피부, 눈, 스트랜드 헤어 | WebGPU | 개발 중, 프리뷰에 없음 |

시험한 그래픽 카드는 RTX 5090, L40S, Apple M5 Max, M2 Max입니다. DLSS 5는 실험 단계이며 이 프리뷰의 패치에는 없습니다. 레이 쿼리와 업스케일러에 잘못되거나 위험한 호출을 보내는 88개 항목도 확인했습니다. 페이지가 오류를 받을 뿐, 충돌은 없었습니다.

<img src="docs/assets/upscale.jpg" alt="같은 탁자 두 장. 왼쪽은 2560x1440으로 그리고 자체 디노이저를 쓴 것, 오른쪽은 1280x720으로 그리고 DLSS 레이 리컨스트럭션으로 복원한 것">

<sub>움직이는 장면 하나를 RTX 5090의 런타임에서 그렸습니다. 왼쪽은 2560x1440으로 레이 트레이싱하고 자체 디노이저를 쓴 화면, 오른쪽은 1280x720으로 레이 트레이싱하고 DLSS 레이 리컨스트럭션을 쓴 화면입니다.</sub>

### 사람 캐릭터

키트는 glTF 파일의 캐릭터를 그립니다. 스켈레톤이 있는 스킨 메시, 얼굴용 블렌드 셰이프, 애니메이션 클립, 텍스처를 지원합니다. 정점마다 영향이 가장 큰 본 네 개만 쓰고, 블렌드 셰이프가 512개를 넘는 메시는 거부합니다.

**MetaHuman.** Unreal Engine이나 Blender에서 glTF로 내보내면 MetaHuman도 같은 요소로 이루어지므로 키트로 그릴 수 있을 것으로 봅니다. 다만 그렇게 내보낸 파일을 아직 시험해 보지는 않았습니다. 스트랜드 헤어, 페이스 리그의 로직, 여러 층으로 된 피부와 눈 머티리얼은 넘어오지 않습니다. 처음으로 해 보고 싶다면 [9번 과제](CONTRIBUTING.md#first-tasks)를 보세요. MetaHuman은 Epic Games의 제품이고, 이 프로젝트는 Epic Games와 관계가 없습니다.

## 아직 없는 것과 다음에 할 일

다음에 할 일입니다. 순서는 바뀔 수 있습니다.

1. 보안 업데이트가 되는, 서명된 런타임 배포
2. 실제 Steam 업로드, 이어서 로그인, 오버레이, 도전 과제
3. Linux와 Steam Deck

완성된 게임에 아직 저희 이름이 보이는 곳 중 저희가 아는 것은 이렇습니다. Windows에서는 실행 파일 이름이 `ignis.exe`라서 작업 관리자의 세부 정보 탭에 그렇게 표시됩니다. Mac에서는 활성 상태 보기에 도우미 프로세스가 "Ignis Helper"로 나옵니다. 게임 파일이 심하게 손상되어 이름을 읽을 수 없으면 안내 창의 제목이 "Ignis"입니다.

그 밖에 AMD와 Intel 그래픽 카드 시험, 실제 Windows와 Apple 인증서로 서명한 빌드, 모바일과 콘솔 지원이 없습니다. 설치형 게임의 자동 업데이트는 Windows에서 확인했고, Mac에서는 단계별로만 확인했을 뿐 전체 과정은 아직입니다. 저희 테스트 중 상당수는 저희 장비에 맞춰 작성되어 아직 이 저장소에 없습니다.

## 함께할 분을 찾습니다

저희는 작은 팀이고, 도움이 필요한 곳은 위 목록에 있습니다. 이런 분을 찾습니다.

- 실제 게임을 패키징해 보고 무엇이 깨지는지 알려 주실 게임 개발자
- 그래픽, Chromium, Windows, macOS, Rust, 네트워크를 잘 아는 분
- 문서를 명확하게 쓰는 분
- 소프트웨어 방어 경험이 있고 비공개 보안 작업에 참여하실 분

[CONTRIBUTING.md](CONTRIBUTING.md)(영어)에 저희 장비 없이도 시작할 수 있는 과제를 모아 두었습니다. 게임이 안 돌아간다는 제보도 기여입니다. [제보 양식](../../issues/new?template=game.yml)을 이용해 주세요.

보안 취약점을 찾으셨다면 [비공개로 알려 주세요](SECURITY.md).

## 구조

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-ko-dark.svg">
  <img src="docs/assets/how-ko-light.svg" alt="코딩 에이전트가 게임 폴더를 만들고 플레이한다. ignis 도구가 이 폴더로 웹 버전, 설치형 게임, 프로그램을 만든다. 키트는 게임 안에, 런타임은 설치형 게임과 프로그램 아래에 있다. 멀티플레이와 보안 모듈은 비공개이며 선택 사항이다.">
</picture></p>

| 폴더 | 내용 |
|---|---|
| [`kit/`](kit/README.md) | 그래픽 키트. JavaScript와 WGSL |
| [`tool/`](tool/README.md) | `ignis` 명령과 런처. Rust |
| [`mcp/`](mcp/README.md) | 에이전트용 서버. Rust |
| [`browser/`](browser/README.md) | 런타임. Chromium 159용 [패치](docs/PATCHES.md)와 빌드 스크립트 |
| [`examples/`](examples/README.md), [`tests/`](tests/README.md) | Matthew Abides의 랠리 게임과 저희가 만든 작은 예제, 런타임을 시험하는 페이지 |
| [`docs/`](docs/START.md) | [첫 한 시간](docs/START.md), [그래픽](docs/GRAPHICS.md), [패키징](docs/PACKAGING.md), [패치](docs/PATCHES.md) (모두 영어) |

## 라이선스

저희가 만든 부분은 [BSD 3-Clause](LICENSE)입니다. [`examples/rallybench/game/`](examples/rallybench/README.md)의 게임은 Matthew Abides의 작품이며 원래 라이선스를 그대로 따릅니다. 패치 대상인 Chromium에는 별도의 라이선스가 있습니다. DLSS, FSR, MetalFX는 각각 NVIDIA, AMD, Apple의 것이며 이 저장소에 들어 있지 않습니다. 앞의 두 가지는 빌드 스크립트가 내려받습니다.
