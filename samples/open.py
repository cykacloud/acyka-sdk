# show
from acyka import Acyka

with Acyka() as acyka:
    anime = acyka.anime(shikimori_id=52991)
    print(anime.name, anime.episodes)
# end
