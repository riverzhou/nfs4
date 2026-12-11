int __usercall sub_4756A0@<eax>(int a1@<eax>, int a2@<edx>)
{
  int v2; // eax
  const char *v3; // eax
  const char *v5; // [esp-4h] [ebp-Ch]

  v2 = sub_472720(a1);
  v3 = (const char *)sub_4FC9D0(v2);
  return sprintf_(a2, "%sCars\\%s\\car.FEC", v3, v5);
}
