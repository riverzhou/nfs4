int __usercall sub_473990@<eax>(int a1@<eax>, int a2@<edx>)
{
  int v3; // [esp-4h] [ebp-Ch]
  int v4; // [esp-4h] [ebp-Ch]

  if ( a1 != 0 )
  {
    v3 = sub_4FC9D0(a1);
    return sprintf_(a2, "%sCars", v3);
  }
  else
  {
    v4 = sub_4FC9D0(0);
    return sprintf_(a2, "%s", v4);
  }
}
