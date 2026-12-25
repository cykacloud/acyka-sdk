# show
import os

from acyka import Acyka

with Acyka(os.environ["ACYKA_ID"], os.environ["ACYKA_SECRET"]) as acyka:
    anime = acyka.anime(shikimori_id=52991)
    print(anime.name, anime.year, anime.score.value)
# end
