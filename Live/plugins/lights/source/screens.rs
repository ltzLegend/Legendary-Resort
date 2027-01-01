struct Screen {tint:Rgb, second:Rgb, offset:u32, slots:bool}
const SCREENS:[Screen;9]=[
Screen{tint:[151, 223, 161],second:[233, 191, 150],offset:0,slots:false}, // pit-east baseball
Screen{tint:[151, 223, 161],second:[233, 191, 150],offset:0,slots:false}, // pit-east baseball
Screen{tint:[168, 183, 245],second:[236, 164, 163],offset:2789,slots:false}, // pit-west boxing
Screen{tint:[168, 183, 245],second:[236, 164, 163],offset:2789,slots:false}, // pit-west boxing
Screen{tint:[208, 166, 135],second:[153, 196, 250],offset:5578,slots:true}, // slots-center motorsport
Screen{tint:[130, 194, 227],second:[170, 223, 184],offset:175,slots:true}, // slots-east tennis
Screen{tint:[139, 219, 167],second:[180, 216, 243],offset:2964,slots:true}, // slots-west football
Screen{tint:[159, 204, 252],second:[222, 233, 254],offset:5753,slots:false}, // tables-east hockey
Screen{tint:[245, 182, 111],second:[193, 228, 242],offset:350,slots:false}, // tables-west basketball
];
