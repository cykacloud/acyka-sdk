import os

# show
from acyka import AsyncAcyka


async def main() -> None:
    async with AsyncAcyka(os.environ["ACYKA_ID"], os.environ["ACYKA_SECRET"]) as acyka:
        anime = await acyka.anime(shikimori_id=52991)
        async for one in acyka.catalog_all(genres=["Drama"]):
            print(one.name)
        # end
        print(anime)
