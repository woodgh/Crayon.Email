import indigoStamp from "../assets/indigo-stamp.png";
import indigoFruit from "../assets/indigo-fruit.png";
import indigoFavicon from "../assets/indigo-favicon.png";
import raspberryStamp from "../assets/raspberry-stamp.png";
import raspberryFruit from "../assets/raspberry-fruit.png";
import raspberryFavicon from "../assets/raspberry-favicon.png";
import strawberryStamp from "../assets/strawberry-stamp.png";
import strawberryFruit from "../assets/strawberry-fruit.png";
import strawberryFavicon from "../assets/strawberry-favicon.png";

/** 색 테마마다 하나씩 있는 베리 그림. 테마 이름이 곧 그림 이름이다. */
export type Berry = "strawberry" | "raspberry" | "indigo";

/** stamp: 우표 로고, fruit: 우표에서 열매와 잎만 오린 그림(로딩 화면), favicon: 32px 탭 아이콘. */
export const berryArt: Record<Berry, { stamp: string; fruit: string; favicon: string }> = {
  strawberry: { stamp: strawberryStamp, fruit: strawberryFruit, favicon: strawberryFavicon },
  raspberry: { stamp: raspberryStamp, fruit: raspberryFruit, favicon: raspberryFavicon },
  indigo: { stamp: indigoStamp, fruit: indigoFruit, favicon: indigoFavicon },
};
