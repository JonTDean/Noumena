window.NOUMENA_ART = {
  "schema_version": 1,
  "status": "art-prototype",
  "pixels_per_tile": 64,
  "directions": [
    "south",
    "east",
    "north",
    "west"
  ],
  "actors": {
    "colonist": {
      "pivot": [
        64,
        112
      ],
      "layers": [
        "body",
        "clothing",
        "hair"
      ],
      "atlases": {
        "body": "atlases/body.png",
        "clothing": "atlases/clothing.png",
        "hair": "atlases/hair.png"
      },
      "states": {
        "idle": {
          "duration_ms": 400,
          "loop": true,
          "directions": {
            "south": [
              [
                0,
                0,
                128,
                128
              ],
              [
                128,
                0,
                128,
                128
              ]
            ],
            "east": [
              [
                0,
                256,
                128,
                128
              ],
              [
                128,
                256,
                128,
                128
              ]
            ],
            "north": [
              [
                0,
                512,
                128,
                128
              ],
              [
                128,
                512,
                128,
                128
              ]
            ],
            "west": [
              [
                0,
                768,
                128,
                128
              ],
              [
                128,
                768,
                128,
                128
              ]
            ]
          }
        },
        "walk": {
          "duration_ms": 120,
          "loop": true,
          "directions": {
            "south": [
              [
                256,
                0,
                128,
                128
              ],
              [
                384,
                0,
                128,
                128
              ],
              [
                512,
                0,
                128,
                128
              ],
              [
                640,
                0,
                128,
                128
              ],
              [
                768,
                0,
                128,
                128
              ],
              [
                0,
                128,
                128,
                128
              ]
            ],
            "east": [
              [
                256,
                256,
                128,
                128
              ],
              [
                384,
                256,
                128,
                128
              ],
              [
                512,
                256,
                128,
                128
              ],
              [
                640,
                256,
                128,
                128
              ],
              [
                768,
                256,
                128,
                128
              ],
              [
                0,
                384,
                128,
                128
              ]
            ],
            "north": [
              [
                256,
                512,
                128,
                128
              ],
              [
                384,
                512,
                128,
                128
              ],
              [
                512,
                512,
                128,
                128
              ],
              [
                640,
                512,
                128,
                128
              ],
              [
                768,
                512,
                128,
                128
              ],
              [
                0,
                640,
                128,
                128
              ]
            ],
            "west": [
              [
                256,
                768,
                128,
                128
              ],
              [
                384,
                768,
                128,
                128
              ],
              [
                512,
                768,
                128,
                128
              ],
              [
                640,
                768,
                128,
                128
              ],
              [
                768,
                768,
                128,
                128
              ],
              [
                0,
                896,
                128,
                128
              ]
            ]
          }
        },
        "work": {
          "duration_ms": 180,
          "loop": true,
          "directions": {
            "south": [
              [
                128,
                128,
                128,
                128
              ],
              [
                256,
                128,
                128,
                128
              ],
              [
                384,
                128,
                128,
                128
              ],
              [
                512,
                128,
                128,
                128
              ]
            ],
            "east": [
              [
                128,
                384,
                128,
                128
              ],
              [
                256,
                384,
                128,
                128
              ],
              [
                384,
                384,
                128,
                128
              ],
              [
                512,
                384,
                128,
                128
              ]
            ],
            "north": [
              [
                128,
                640,
                128,
                128
              ],
              [
                256,
                640,
                128,
                128
              ],
              [
                384,
                640,
                128,
                128
              ],
              [
                512,
                640,
                128,
                128
              ]
            ],
            "west": [
              [
                128,
                896,
                128,
                128
              ],
              [
                256,
                896,
                128,
                128
              ],
              [
                384,
                896,
                128,
                128
              ],
              [
                512,
                896,
                128,
                128
              ]
            ]
          }
        },
        "rest": {
          "duration_ms": 600,
          "loop": true,
          "directions": {
            "south": [
              [
                640,
                128,
                128,
                128
              ],
              [
                768,
                128,
                128,
                128
              ]
            ],
            "east": [
              [
                640,
                384,
                128,
                128
              ],
              [
                768,
                384,
                128,
                128
              ]
            ],
            "north": [
              [
                640,
                640,
                128,
                128
              ],
              [
                768,
                640,
                128,
                128
              ]
            ],
            "west": [
              [
                640,
                896,
                128,
                128
              ],
              [
                768,
                896,
                128,
                128
              ]
            ]
          }
        }
      }
    },
    "grazer": {
      "pivot": [
        64,
        112
      ],
      "layers": [
        "grazer"
      ],
      "atlases": {
        "grazer": "atlases/grazer.png"
      },
      "states": {
        "idle": {
          "duration_ms": 400,
          "loop": true,
          "directions": {
            "south": [
              [
                0,
                0,
                128,
                128
              ]
            ],
            "east": [
              [
                128,
                0,
                128,
                128
              ]
            ],
            "north": [
              [
                256,
                0,
                128,
                128
              ]
            ],
            "west": [
              [
                384,
                0,
                128,
                128
              ]
            ]
          }
        },
        "graze": {
          "duration_ms": 250,
          "loop": true,
          "directions": {
            "south": [
              [
                0,
                128,
                128,
                128
              ],
              [
                128,
                128,
                128,
                128
              ],
              [
                256,
                128,
                128,
                128
              ],
              [
                384,
                128,
                128,
                128
              ]
            ]
          }
        }
      }
    }
  },
  "props": {
    "grass-ground": {
      "atlas": "atlases/environment.png",
      "rect": [
        0,
        0,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 1
    },
    "dirt-ground": {
      "atlas": "atlases/environment.png",
      "rect": [
        256,
        0,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 1
    },
    "stone-ground": {
      "atlas": "atlases/environment.png",
      "rect": [
        512,
        0,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 1
    },
    "grass-healthy": {
      "atlas": "atlases/environment.png",
      "rect": [
        768,
        0,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 2
    },
    "grass-depleted": {
      "atlas": "atlases/environment.png",
      "rect": [
        0,
        256,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 2
    },
    "tree": {
      "atlas": "atlases/environment.png",
      "rect": [
        256,
        256,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 4
    },
    "rock-round": {
      "atlas": "atlases/environment.png",
      "rect": [
        512,
        256,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 2
    },
    "rock-angular": {
      "atlas": "atlases/environment.png",
      "rect": [
        768,
        256,
        256,
        256
      ],
      "pivot": [
        128,
        224
      ],
      "world_tiles": 2
    }
  }
};
