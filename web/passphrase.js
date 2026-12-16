const words = `
acorn actor alarm album almond anchor angel ankle ant apple apron arch arrow ash atlas attic
badge bagel baker balloon bamboo banana barn barrel basket bath beach bean bear beard bee bell belt bench berry bike bird biscuit blade blanket block bloom boat bone book boot bowl box branch bread brick bridge broom brush bubble bucket buckle bunny burger bus bush butter button
cabin cable cactus cake camel camera camp candle candy canoe canvas canyon cape captain carrot cart castle cat cave cedar cello chain chair chalk cheese cherry chest chicken chili chip circle city clam clay cliff clock cloud clover coat cocoa coconut comet compass cookie coral corn couch crab crane creek crown crumb cube cup curtain
daisy dance dart dawn deck deer desk dial diary dice dime diner dish dock dog doll dolphin dome donut door dove dragon dream dress drum duck dune dusk
eagle earth egg elbow elephant elm engine eraser
fairy falcon fan farm feather fence fern ferry fig film fin fire fish flag flame flash fleece flute foam fog fork fox frame frog frost fruit
garden gate gecko gem ghost ginger giraffe glass globe glove goat gold goose grape grass gravel gravy grill guitar gum
hammer hammock hamster harbor hat hawk hay heart hedge helmet herb hill hinge hippo hive honey hook horn horse hose house
igloo ink island ivy
jacket jam jar jazz jeep jelly jet jewel juice jungle
kangaroo kayak kettle key keyboard king kite kitten kiwi knot koala
ladder lake lamb lamp lantern leaf leash lemon lens leopard lime lion lizard llama loaf lock log lotus lynx
map maple marble marker mask mast match maze melon mint mirror mitten mold monkey moon moose mop moss moth motor mouse mug mule mushroom
napkin nest net noodle note nut
oak oat ocean olive onion orange orchid otter oven owl
paddle panda panther paper park parrot pasta patch peach pear pebble pen pencil penny pepper piano pickle pie pig pillow pine pirate pizza planet plate plum pocket pond pony pool porch potato pouch pretzel prize pumpkin puppet puppy purse puzzle
queen quilt
rabbit raccoon radio raft rail rain rainbow rake ranch raven reef ribbon rice ridge ring river road robin rocket rock roof rope rose rug ruler
saddle sail salad salmon salt sand sandal scarf scooter seal seed shark sheep shell shelf ship shirt shoe shore shovel shrimp silver skate ski sky sled sleeve slug snail snake snow soap sock soda sofa soup sparrow spice spider spoon spring spruce squash squirrel stamp star steak steam stick stone stool storm straw string stump sugar sun swan sweater swing
table taco tail tape tea tent thorn thread thunder ticket tiger tile toast tomato torch tower toy trail train tray tree trout truck tulip tuna tunnel turkey turtle twig
umbrella uncle
valley van vase velvet vest vine violin
waffle wagon wall walnut wand watch wave whale wheat wheel whisk willow wind wing wolf wood worm wrench
yak yarn yoga
zebra zipper
`.trim().split(/\s+/);

const symbols = "!@#$%&*+-=?";
const randomValue = new Uint32Array(1);
const randomRange = 2 ** 32;

function randomIndex(size) {
    // Discard the incomplete bucket to give every choice the same probability.
    const limit = randomRange - randomRange % size;
    do {
        crypto.getRandomValues(randomValue);
    } while (randomValue[0] >= limit);
    return randomValue[0] % size;
}

export function generatePassphrase(wordCount, useSymbols) {
    const chosen = Array.from({ length: wordCount }, () => words[randomIndex(words.length)]);
    return chosen.reduce((phrase, word) => {
        const separator = useSymbols ? symbols[randomIndex(symbols.length)] : "_";
        return phrase + separator + word;
    });
}
