import { SailsIdlParser } from "sails-js-parser";

// Set your IDL
const idl = `

!@sails: 1.0.0-beta.3

service Counter@0x41749fa3265b4726 {
    functions {
        DoSomething() -> String;
    }
}

program Counter.opt {
    constructors {
        Create();
    }
    services {
        Counter@0x41749fa3265b4726,
    }
}
`;

const parser = await SailsIdlParser.new();
const program = parser.parse(idl);

console.log("Finished!");

