int __usercall sub_472690@<eax>(int a1@<eax>, _BYTE *a2@<edx>)
{
  int v3; // eax
  int v4; // eax
  int v5; // [esp-8h] [ebp-14h]
  int v6; // [esp-8h] [ebp-14h]
  int v9; // [esp+8h] [ebp-4h]

  *a2 = 0;
  v9 = sub_4734F0();
  if ( v9 == 0 )
    return -1;
  if ( sub_472D40() != 0 || (*(_BYTE *)(v9 + 888) & 8) != 0 )
  {
    v3 = sub_472720(a1);
    v5 = sub_4FC9D0(v3);
    sprintf_(a2, aScarsS, v5);
  }
  else
  {
    v4 = sub_472720(a1);
    v6 = sub_4FC9D0(v4);
    sprintf_(a2, aSS_7, v6);
  }
  return 0;
}
