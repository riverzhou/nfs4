int __usercall sub_41CC00@<eax>(int a1@<eax>, int a2@<edx>)
{
  int v3; // [esp+8h] [ebp-Ch]

  v3 = 8 - (7 - a2);
  if ( v3 < 0 )
    v3 = 0;
  if ( v3 >= 16 )
    LOBYTE(v3) = 15;
  return (1 << (15 - v3)) & *(_DWORD *)(84 * a1 + dword_64F1A4 + 76);
}
