
#[test] fn demo_cheapest_and_avg(){let a=ara1839::demo_analysis();assert!(a.headline.contains("Chiang Mai"));assert!(a.headline.contains("1231.25"));}
#[test] fn monthly_sum_and_verdicts(){let j=ara1839::json::parse(r#"{"bases":[{"name":"X","rent":100,"cowork":0,"food":50,"transport":10,"internet_mbps":50,"visa_days":30,"planned_days":45}]}"#).unwrap();
 let a=ara1839::analyze(&j).unwrap();assert_eq!(a.items[0].value,160.0);assert!(a.items[0].detail.contains("OVERSTAY"));}
#[test] fn tight_margin(){let j=ara1839::json::parse(r#"{"bases":[{"name":"X","rent":1,"cowork":10,"food":1,"transport":1,"internet_mbps":200,"visa_days":60,"planned_days":58}]}"#).unwrap();
 let a=ara1839::analyze(&j).unwrap();assert!(a.items[0].detail.contains("tight"));assert!(a.items[0].detail.contains("workspace 100"));}
#[test] fn rejects_empty_and_bad_visa(){assert!(ara1839::analyze(&ara1839::json::parse(r#"{"bases":[]}"#).unwrap()).is_err());
 assert!(ara1839::analyze(&ara1839::json::parse(r#"{"bases":[{"name":"X","rent":1,"cowork":1,"food":1,"transport":1,"internet_mbps":1,"visa_days":0,"planned_days":1}]}"#).unwrap()).is_err());}
#[test] fn json_parser_nested(){let j=ara1839::json::parse(r#"{"a":[1,2.5,"xé",true,null]}"#).unwrap();assert_eq!(j.get("a").unwrap().arr().unwrap().len(),5);}
#[test] fn chart_deterministic(){let a=ara1839::demo_analysis();assert_eq!(ara1839::chart_svg(&a),ara1839::chart_svg(&a));assert!(ara1839::chart_svg(&a).contains("1655.00"));}

#[test] fn trilingual_page_and_readmes(){
 let p=ara1839::pagina::PAGE;
 for l in ["\"en\":","\"pt\":","\"es\":"]{assert!(p.contains(l),"missing {l}");}
 for k in ["title","sub","hero","note","demo","analyze","input","result","summary","footer"]{
   assert!(p.matches(&format!("\"{k}\":")).count()>=3,"key {k} not in 3 languages");}
 assert!(p.contains("localStorage")&&p.contains("data-lang"));
 let root=env!("CARGO_MANIFEST_DIR");
 for f in ["README.md","README.pt-BR.md","README.es.md"]{
   let s=std::fs::read_to_string(format!("{root}/{f}")).unwrap();
   assert!(s.contains("README.pt-BR.md")&&s.contains("README.es.md")&&s.contains("demo.gif"),"{f} links");}
}
#[test] fn result_json_shape(){let s=ara1839::result_json(&ara1839::demo_analysis());assert!(s.contains("\"agent\":\"ara1839\""));assert!(ara1839::json::parse(&s).is_ok());}
