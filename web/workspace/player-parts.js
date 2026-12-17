const HEADS = ['Male', 'Female'].flatMap(head => ['Swept', 'Tousled', 'Ponytail'].map(hair => [head, hair]));

export function playerParts({ head, hair, jacket, bag, shoes, bottoms }) {
  const canvas = jacket === 'Canvas';
  const shorts = bottoms === 'Shorts';
  const sneakers = shoes === 'Sneakers';
  return {
    ...Object.fromEntries(HEADS.map(([h, style]) => [`Head_${h}_${style}`, h === head && style === hair])),
    // Every head but the original brings its own neck.
    Neck: head === 'Male' && hair === 'Swept',
    Jacket: canvas,
    JacketLining: canvas,
    Placket: canvas && bag !== 'Satchel',
    Tee: canvas,
    Sleeve_L: canvas,
    Sleeve_R: canvas,
    Forearm_L: canvas,
    Forearm_R: canvas,
    Base_Tee: !canvas,
    Body: !canvas,
    TeeSleeve_L: !canvas,
    TeeSleeve_R: !canvas,
    Arm_L: !canvas,
    Arm_R: !canvas,
    Cargos: !shorts,
    Waist: !shorts,
    Shorts: shorts,
    Shorts_L: shorts,
    Shorts_R: shorts,
    Leg_L: shorts,
    Leg_R: shorts,
    Satchel: canvas && bag === 'Satchel',
    Satchel_Tee: !canvas && bag === 'Satchel',
    ShoulderStrap: !canvas && bag === 'Satchel',
    RearStrap: !canvas && bag === 'Satchel',
    Sneaker_L: sneakers,
    Sneaker_R: sneakers,
    Foot_L: !sneakers,
    Foot_R: !sneakers,
  };
}
