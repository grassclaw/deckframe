using DocumentFormat.OpenXml.Packaging;
using DocumentFormat.OpenXml.Validation;
if (args.Length == 0) throw new ArgumentException("Supply a .pptx path");
foreach(var path in args){
    using var presentation = PresentationDocument.Open(path, false);
    var errors = new OpenXmlValidator().Validate(presentation).ToList();
    foreach (var e in errors.Take(12)){
        Console.Error.WriteLine($"{e.Part?.Uri} {e.Path?.XPath} {e.Description}");
    }
    Console.WriteLine($"{path}   {errors.Count} errors");
    if (errors.Count > 0) Environment.ExitCode = 1;
}
