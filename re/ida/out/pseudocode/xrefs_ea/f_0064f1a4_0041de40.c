int __usercall sub_41DE40@<eax>(int a1@<eax>)
{
  int i; // [esp+8h] [ebp-Ch]
  int j; // [esp+8h] [ebp-Ch]
  int k; // [esp+8h] [ebp-Ch]
  int v5; // [esp+Ch] [ebp-8h]
  int v6; // [esp+10h] [ebp-4h]

  v5 = -1;
  v6 = -1;
  for ( i = 0; i < 32; ++i )
  {
    if ( ((1 << i) & *(_DWORD *)(dword_64F1A4 + 84 * a1 + 76)) != 0 )
    {
      v5 = i;
      break;
    }
  }
  for ( j = 31; j >= 0; --j )
  {
    if ( ((1 << j) & *(_DWORD *)(dword_64F1A4 + 84 * a1 + 76)) != 0 )
    {
      v6 = j;
      break;
    }
  }
  for ( k = v5; k < v6; ++k )
  {
    if ( ((1 << k) & *(_DWORD *)(dword_64F1A4 + 84 * a1 + 76)) == 0 )
      return 1;
  }
  return 0;
}
